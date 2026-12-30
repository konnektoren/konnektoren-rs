ARG RUST_VERSION=1.100
FROM rust:${RUST_VERSION}-trixie AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock README.md ./
COPY src ./src
# Embedded into konnektoren-core at compile time
COPY assets ./assets
# Cargo needs every workspace member, also those that are not built here
COPY konnektoren-asset-loader ./konnektoren-asset-loader
COPY konnektoren-asset-loader-derive ./konnektoren-asset-loader-derive
COPY konnektoren-content ./konnektoren-content
COPY konnektoren-core ./konnektoren-core
COPY konnektoren-page ./konnektoren-page
COPY konnektoren-platform ./konnektoren-platform
COPY konnektoren-tests ./konnektoren-tests
COPY konnektoren-tui ./konnektoren-tui
RUN cargo build --locked -p konnektoren-tui --bin konnektoren-tui-ssh --features ssh --release

FROM debian:trixie-slim
# iproute2 provides `ss` for the health check
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    iproute2 \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 1000 konnektoren \
    && useradd --uid 1000 --gid konnektoren --create-home konnektoren \
    && install -d -o konnektoren -g konnektoren /app /app/data

COPY --from=builder /app/target/release/konnektoren-tui-ssh /usr/local/bin/konnektoren-tui-ssh
WORKDIR /app
# UID 1000 keeps the SSH host key in existing /app/data volumes readable
USER konnektoren
ENV RUST_LOG=info
EXPOSE 2222
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ss -ltn "sport = :${SSH_PORT:-2222}" | grep -q LISTEN
CMD ["konnektoren-tui-ssh"]
