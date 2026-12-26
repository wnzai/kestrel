//! Decode HTTP content codings in reverse order, with backpressure at every layer.
use async_compression::tokio::bufread::{BrotliDecoder, DeflateDecoder, GzipDecoder, ZlibDecoder};
use axum::{
    body::Bytes,
    http::{HeaderMap, header},
};
use futures_util::{Stream, StreamExt, TryStreamExt};
use std::{
    io,
    pin::Pin,
    sync::{Arc, LazyLock},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, BufReader},
    sync::{OwnedSemaphorePermit, Semaphore},
};
use tokio_util::io::{ReaderStream, StreamReader};

const BLOCK: usize = 16 * 1024;
const BUDGET: usize = 32 * 1024 * 1024 / BLOCK;
const DECODER_BUDGET: usize = 16 * 1024 * 1024 / BLOCK;
static BUFFERS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(BUDGET)));
// Decoder state can grow before a single output byte is produced. Account for
// RFC 7932's maximum window separately from the decoded JSON allocations.
static DECODERS: LazyLock<Arc<Semaphore>> =
    LazyLock::new(|| Arc::new(Semaphore::new(DECODER_BUDGET)));

enum Encoding {
    Gzip,
    Deflate,
    Brotli,
}

pub struct Decoding {
    layers: Vec<Encoding>,
    _permit: OwnedSemaphorePermit,
}

#[derive(Debug)]
struct BudgetExceeded;

impl std::fmt::Display for BudgetExceeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(EXHAUSTED)
    }
}

impl std::error::Error for BudgetExceeded {}

const LARGE: &str = "upstream_json_too_large";
const EXHAUSTED: &str = "upstream_decompression_budget_exceeded";

pub fn prepare(
    headers: &mut HeaderMap,
    no_body: bool,
    sse: bool,
) -> Result<Decoding, &'static str> {
    let unsupported = if sse {
        "unsupported_sse_encoding"
    } else {
        "unsupported_content_encoding"
    };
    let mut layers = Vec::new();
    let mut units = 0;
    if !no_body {
        for value in headers.get_all(header::CONTENT_ENCODING) {
            for token in value
                .to_str()
                .map_err(|_| unsupported)?
                .split(',')
                .map(str::trim)
            {
                let layer = match token.to_ascii_lowercase().as_str() {
                    "" | "identity" => continue,
                    "gzip" | "x-gzip" => Encoding::Gzip,
                    "deflate" => Encoding::Deflate,
                    "br" => Encoding::Brotli,
                    _ => return Err(unsupported),
                };
                if layers.len() == 8 {
                    return Err(unsupported);
                }
                units += match layer {
                    Encoding::Brotli => 0,
                    Encoding::Gzip | Encoding::Deflate => 128 * 1024 / BLOCK,
                };
                layers.push(layer);
            }
        }
    }
    let permit = DECODERS
        .clone()
        .try_acquire_many_owned(units as u32)
        .map_err(|_| EXHAUSTED)?;
    if headers.remove(header::CONTENT_ENCODING).is_some() && (no_body || !layers.is_empty()) {
        headers.remove(header::CONTENT_LENGTH);
    }
    Ok(Decoding {
        layers,
        _permit: permit,
    })
}

type Reader = Pin<Box<dyn AsyncRead + Send>>;

async fn decoder(
    mut reader: Reader,
    encoding: Encoding,
    permit: &mut OwnedSemaphorePermit,
) -> io::Result<Reader> {
    // A two-byte prefix may span HTTP chunks or the output of another decoder.
    // Only fall back on an invalid RFC 1950 header, never on checksum failure.
    let mut prefix = [0; 2];
    let mut len = 0;
    while len < prefix.len() {
        let n = reader.read(&mut prefix[len..]).await?;
        if n == 0 {
            break;
        }
        len += n;
    }
    if len == 0 {
        return Ok(reader);
    }
    if matches!(encoding, Encoding::Brotli) {
        // RFC 7932 §9.1 encodes WBITS in the first byte, low bits first.
        // Reserve the advertised ring size before the decoder allocates it.
        let window_bits = match prefix[0] & 15 {
            n if n & 1 == 0 => 16,
            1 => match (prefix[0] >> 4) & 7 {
                0 => 17,
                1 => 24, // Reserved bit pattern, charge the maximum.
                n => 8 + n,
            },
            n => 17 + (n >> 1),
        };
        let units = (1usize << window_bits).div_ceil(BLOCK);
        let extra = DECODERS
            .clone()
            .try_acquire_many_owned(units as u32)
            .map_err(|_| io::Error::other(BudgetExceeded))?;
        permit.merge(extra);
    }
    let zlib = len == 2
        && prefix[0] & 15 == 8
        && prefix[0] >> 4 <= 7
        && u16::from_be_bytes(prefix) % 31 == 0;
    let input = BufReader::new(std::io::Cursor::new(prefix).take(len as u64).chain(reader));
    Ok(match encoding {
        Encoding::Gzip => {
            let mut gzip = GzipDecoder::new(input);
            gzip.multiple_members(true);
            Box::pin(gzip)
        }
        Encoding::Deflate if zlib => Box::pin(ZlibDecoder::new(input)),
        Encoding::Deflate => Box::pin(DeflateDecoder::new(input)),
        Encoding::Brotli => Box::pin(BrotliDecoder::new(input)),
    })
}

impl Decoding {
    pub fn is_encoded(&self) -> bool {
        !self.layers.is_empty()
    }

    pub fn stream(
        mut self,
        response: reqwest::Response,
    ) -> impl Stream<Item = io::Result<Bytes>> + Send {
        async_stream::try_stream! {
            let mut wire = response.bytes_stream().map_err(io::Error::other);
            if self.layers.is_empty() {
                while let Some(chunk) = wire.next().await { yield chunk?; }
            } else {
                let mut reader: Reader = Box::pin(StreamReader::new(wire));
                for layer in self.layers.into_iter().rev() {
                    reader = decoder(reader, layer, &mut self._permit).await?;
                }
                let mut decoded = ReaderStream::with_capacity(reader, BLOCK);
                while let Some(chunk) = decoded.next().await { yield chunk?; }
            }
            drop(self._permit);
        }
    }

    pub async fn read(
        self,
        response: reqwest::Response,
        limit: usize,
    ) -> Result<Bytes, &'static str> {
        if self.layers.is_empty() && response.content_length().is_some_and(|n| n > limit as u64) {
            return Err(LARGE);
        }
        let mut raw = Buffer::new()?;
        let stream = self.stream(response);
        futures_util::pin_mut!(stream);
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|err| {
                if err.get_ref().is_some_and(|e| e.is::<BudgetExceeded>()) {
                    EXHAUSTED
                } else {
                    "upstream_body_error"
                }
            })?;
            raw.extend(&chunk, limit)?;
        }
        // Keep the reservation through validation and downstream delivery.
        Ok(Bytes::from_owner(raw))
    }
}

pub(crate) struct Buffer {
    bytes: Vec<u8>,
    permit: OwnedSemaphorePermit,
}

impl Buffer {
    pub fn new() -> Result<Self, &'static str> {
        Ok(Self {
            bytes: Vec::new(),
            permit: BUFFERS
                .clone()
                .try_acquire_many_owned(0)
                .map_err(|_| EXHAUSTED)?,
        })
    }

    pub fn extend(&mut self, chunk: &[u8], limit: usize) -> Result<(), &'static str> {
        let size = self.bytes.len().saturating_add(chunk.len());
        if size > limit {
            return Err(LARGE);
        }
        // Avoid reallocating a large buffer on every 16 KiB read, while
        // keeping small replies small and charging the entire reservation.
        let step = if size <= 256 * 1024 {
            BLOCK
        } else {
            256 * 1024
        };
        let units = (size.div_ceil(step) * step).min(limit).div_ceil(BLOCK);
        if units > self.permit.num_permits() {
            let extra = BUFFERS
                .clone()
                .try_acquire_many_owned((units - self.permit.num_permits()) as u32)
                .map_err(|_| EXHAUSTED)?;
            self.permit.merge(extra);
            self.bytes
                .try_reserve_exact(units * BLOCK - self.bytes.len())
                .map_err(|_| EXHAUSTED)?;
        }
        self.bytes.extend_from_slice(chunk);
        Ok(())
    }
}

impl AsRef<[u8]> for Buffer {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}
