FROM docker.io/library/rust:1.99-slim AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    mkdir src && printf 'fn main() {}\n' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY src ./src
ARG RIZLET_BUILD_COMMIT
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    touch src/main.rs \
    && cargo build --release --locked \
    && install -D /app/target/release/backend /out/backend

FROM docker.io/library/debian:trixie-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system backend \
    && useradd --system --gid backend --home-dir /nonexistent backend
COPY --from=builder --chown=backend:backend /out/backend /usr/local/bin/backend
USER backend
EXPOSE 8000
ENTRYPOINT ["/usr/local/bin/backend"]
