# Stage 1: Build
FROM rust:1.96.0 AS builder

WORKDIR /app
COPY . .
RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

ARG GIT_REVISION
ARG BUILD_DATE
ARG VERSION

LABEL org.opencontainers.image.title="filext" \
      org.opencontainers.image.description="CLI tool that aggregates files by extension" \
      org.opencontainers.image.source="https://github.com/makiura-hakuto/filext" \
      org.opencontainers.image.url="https://makiura-hakuto.github.io/filext/" \
      org.opencontainers.image.version=${VERSION} \
      org.opencontainers.image.revision=${GIT_REVISION} \
      org.opencontainers.image.created=${BUILD_DATE} \
      org.opencontainers.image.licenses="MIT"

COPY --from=builder /app/target/release/filext /app/filext

WORKDIR /data

ENTRYPOINT ["/app/filext"]