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
ARG WHARF_VERSION=0.0.0
WORKDIR /source
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/source/target \
    cargo build --release --locked -p wharf-server -p wharf-cli \
 && install -m 0755 target/release/wharf-server target/release/wharf /usr/local/bin/

FROM debian:${DEBIAN_RELEASE}-slim
ARG WHARF_VERSION=0.0.0
ARG WHARF_REVISION=unknown
LABEL org.opencontainers.image.title="Wharf" \
      org.opencontainers.image.description="A web file server for the drives and S3 buckets of a home server" \
      org.opencontainers.image.source="https://github.com/Chidelma/WHARF" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${WHARF_VERSION}" \
      org.opencontainers.image.revision="${WHARF_REVISION}"
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --user-group --create-home --home-dir /home/wharf wharf \
 && install -d -o wharf -g wharf -m 0750 /config
COPY --from=build /usr/local/bin/wharf-server /usr/local/bin/wharf /usr/local/bin/
COPY --from=web /web/dist/web /usr/share/wharf/web
ENV WHARF_IN_CONTAINER=1 \
    WHARF_SERVER=http://127.0.0.1:8080 \
    WHARF_KEY_FILE=/config/admin.key
USER wharf
WORKDIR /home/wharf
VOLUME ["/config"]
EXPOSE 8080 9000
ENTRYPOINT ["/usr/local/bin/wharf-server", "--web", "/usr/share/wharf/web", "--config", "/config/server.json", "--listen", "0.0.0.0:8080", "--s3-listen", "0.0.0.0:9000"]
