# syntax=docker/dockerfile:1.7

ARG RUST_VERSION=1.97.1
ARG DEBIAN_RELEASE=trixie

FROM rust:${RUST_VERSION}-${DEBIAN_RELEASE} AS kwyckr
ARG KWYCKR_REPOSITORY=https://github.com/d31ma/KWYCKR.git
ARG KWYCKR_COMMIT=1915353e003d0505c35222a37246be66de12de0b
WORKDIR /kwyckr
RUN git init --quiet . \
 && git remote add origin "${KWYCKR_REPOSITORY}" \
 && git fetch --quiet --depth 1 origin "${KWYCKR_COMMIT}" \
 && git checkout --quiet FETCH_HEAD \
 && test "$(git rev-parse HEAD)" = "${KWYCKR_COMMIT}"
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/kwyckr/target \
    cargo build --release --locked -p kwyckr-cli --bin kwyckr \
 && install -m 0755 target/release/kwyckr /usr/local/bin/kwyckr

FROM debian:${DEBIAN_RELEASE}-slim AS web
COPY --from=kwyckr /usr/local/bin/kwyckr /usr/local/bin/kwyckr
WORKDIR /web
COPY web ./
RUN kwyckr bundle --target web

FROM rust:${RUST_VERSION}-${DEBIAN_RELEASE} AS build
ARG SLUICE_VERSION=0.0.0
WORKDIR /source
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/source/target \
    cargo build --release --locked -p sluice-server -p sluice-cli \
 && install -m 0755 target/release/sluice-server target/release/sluice /usr/local/bin/

FROM debian:${DEBIAN_RELEASE}-slim
ARG SLUICE_VERSION=0.0.0
ARG SLUICE_REVISION=unknown
LABEL org.opencontainers.image.title="Sluice" \
      org.opencontainers.image.description="A web file server for the drives and S3 buckets of a home server" \
      org.opencontainers.image.source="https://github.com/Chidelma/SLUICE" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${SLUICE_VERSION}" \
      org.opencontainers.image.revision="${SLUICE_REVISION}"
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --user-group --create-home --home-dir /home/sluice sluice \
 && install -d -o sluice -g sluice -m 0750 /config
COPY --from=build /usr/local/bin/sluice-server /usr/local/bin/sluice /usr/local/bin/
COPY --from=web /web/dist/web /usr/share/sluice/web
ENV SLUICE_IN_CONTAINER=1 \
    SLUICE_SERVER=http://127.0.0.1:8080 \
    SLUICE_KEY_FILE=/config/admin.key
USER sluice
WORKDIR /home/sluice
VOLUME ["/config"]
EXPOSE 8080 9000
ENTRYPOINT ["/usr/local/bin/sluice-server", "--web", "/usr/share/sluice/web", "--config", "/config/server.json", "--listen", "0.0.0.0:8080", "--s3-listen", "0.0.0.0:9000"]
