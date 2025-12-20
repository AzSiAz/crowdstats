# syntax=docker/dockerfile:1
FROM rust:alpine AS builder

WORKDIR /app

RUN apk add --no-cache musl-dev

COPY Cargo.toml ./
COPY src ./src
COPY assets ./assets

RUN cargo build --release

FROM scratch

COPY --from=builder /app/target/release/crowdstats /usr/local/bin/crowdstats
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt

ENV BIND_ADDR=0.0.0.0:3000
ENV SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt
EXPOSE 3000

USER 10001

ENTRYPOINT ["/usr/local/bin/crowdstats"]
