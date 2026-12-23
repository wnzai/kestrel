FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/magpie-rust /usr/local/bin/magpie-rust
COPY --from=build /src/target/release/kestrel /usr/local/bin/kestrel
USER 65532:65532
ENV KESTREL_LISTEN=0.0.0.0:8787
EXPOSE 8787
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD ["curl", "-q", "--fail", "--silent", "--max-time", "2", "--noproxy", "*", "http://127.0.0.1:8787/healthz"]
ENTRYPOINT ["/usr/local/bin/magpie-rust"]
CMD ["serve"]
