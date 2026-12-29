# syntax=docker/dockerfile:1

FROM rust:1.100-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    clang \
    libclang-dev \
    libssl-dev \
    pkg-config \
    protobuf-compiler \
    git \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown

WORKDIR /build
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY primitives ./primitives
COPY runtime ./runtime
COPY node ./node

ENV CARGO_BUILD_JOBS=2
RUN cargo build --release --locked -p lunes-node

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd -r lunes && useradd -r -g lunes -d /data -s /usr/sbin/nologin lunes \
    && mkdir -p /data && chown -R lunes:lunes /data

COPY --from=builder /build/target/release/lunes-node /usr/local/bin/lunes-node
COPY lunes-staging-raw.json /etc/lunes/lunes-staging-raw.json

USER lunes
WORKDIR /data
VOLUME ["/data"]

# P2P (30333) and Prometheus metrics (9615).
# Do NOT expose RPC (9944) publicly on validator nodes.
EXPOSE 30333 9615

ENTRYPOINT ["/usr/local/bin/lunes-node"]
CMD ["--chain", "/etc/lunes/lunes-staging-raw.json", "--base-path", "/data", "--network-backend", "libp2p", "--database", "rocksdb"]
