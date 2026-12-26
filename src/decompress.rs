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
        raw.finish()
    }
}

const CHUNK: usize = 64 * 1024;

pub(crate) struct Buffer {
    chunks: Vec<Vec<u8>>,
    len: usize,
    permit: OwnedSemaphorePermit,
}

struct ReservedBytes {
    bytes: Vec<u8>,
    _permit: OwnedSemaphorePermit,
}

impl AsRef<[u8]> for ReservedBytes {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl Buffer {
    pub fn new() -> Result<Self, &'static str> {
        Self::with_budget(&BUFFERS)
    }

    fn with_budget(budget: &Arc<Semaphore>) -> Result<Self, &'static str> {
        Ok(Self {
            chunks: Vec::new(),
            len: 0,
            permit: budget
                .clone()
                .try_acquire_many_owned(0)
                .map_err(|_| EXHAUSTED)?,
        })
    }

    pub fn extend(&mut self, mut input: &[u8], limit: usize) -> Result<(), &'static str> {
        let size = self.len.saturating_add(input.len());
        if size > limit {
            return Err(LARGE);
        }
        // Growing a contiguous allocation repeatedly can leave dirty pages
        // in macOS MALLOC_LARGE even after rejecting the response.
        while !input.is_empty() {
            if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK) {
                let extra = self
                    .permit
                    .semaphore()
                    .clone()
                    .try_acquire_many_owned((CHUNK / BLOCK) as u32)
                    .map_err(|_| EXHAUSTED)?;
                self.permit.merge(extra);
                self.chunks.push(Vec::with_capacity(CHUNK));
            }
            let chunk = self.chunks.last_mut().unwrap();
            let take = input.len().min(CHUNK - chunk.len());
            chunk.extend_from_slice(&input[..take]);
            input = &input[take..];
            self.len += take;
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<Bytes, &'static str> {
        // Only completed bodies need contiguous storage. Charge the temporary
        // overlap as well as the bytes retained through downstream delivery.
        let (bytes, permit) = match self.chunks.len() {
            0 => return Ok(Bytes::new()),
            1 => (self.chunks.pop().unwrap(), self.permit),
            _ => {
                let permit = self
                    .permit
                    .semaphore()
                    .clone()
                    .try_acquire_many_owned(self.len.div_ceil(BLOCK) as u32)
                    .map_err(|_| EXHAUSTED)?;
                let mut bytes = Vec::with_capacity(self.len);
                for chunk in self.chunks {
                    bytes.extend_from_slice(&chunk);
                }
                (bytes, permit)
            }
        };
        Ok(Bytes::from_owner(ReservedBytes {
            bytes,
            _permit: permit,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_preserve_order_and_charge_the_finished_body_until_drop() {
        let budget = Arc::new(Semaphore::new(16));
        let mut buffer = Buffer::with_budget(&budget).unwrap();
        let input = vec![1; CHUNK - 1];
        let limit = CHUNK + 2;
        buffer.extend(&input, limit).unwrap();
        buffer.extend(&[2, 3, 4], limit).unwrap();
        assert_eq!(buffer.chunks.len(), 2);
        assert!(buffer.chunks.iter().all(|chunk| chunk.capacity() == CHUNK));
        assert_eq!(budget.available_permits(), 8);
        let body = buffer.finish().unwrap();
        assert_eq!(&body[..input.len()], input);
        assert_eq!(&body[input.len()..], &[2, 3, 4]);
        assert_eq!(budget.available_permits(), 11);
        drop(body);
        assert_eq!(budget.available_permits(), 16);
    }

    #[test]
    fn rejected_bodies_release_all_permits_without_flattening() {
        let budget = Arc::new(Semaphore::new(8));
        let collect = |limit| {
            let mut buffer = Buffer::with_budget(&budget)?;
            buffer.extend(&vec![0; CHUNK * 2], limit)?;
            buffer.extend(&[1], limit)?;
            buffer.finish()
        };
        assert_eq!(collect(CHUNK * 2), Err(LARGE));
        assert_eq!(budget.available_permits(), 8);
        assert_eq!(collect(CHUNK * 3), Err(EXHAUSTED));
        assert_eq!(budget.available_permits(), 8);
        let mut buffer = Buffer::with_budget(&budget).unwrap();
        buffer.extend(&vec![0; CHUNK * 2], CHUNK * 2).unwrap();
        assert_eq!(buffer.finish(), Err(EXHAUSTED));
        assert_eq!(budget.available_permits(), 8);
    }
}
