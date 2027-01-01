# syntax=docker/dockerfile:1@sha256:572cebbc2b15e6f84c077742952674889cb63cd5e9b80abdffcbe587b6f19183
# Multi-stage BuildKit-accelerated Dockerfile for CDDM (Code De-Duplication Meister)
# All external base images are pinned to immutable @sha256: digests.

ARG BUN_IMAGE=oven/bun:1.5.0-slim@sha256:87bb0c95059d336a4f0eeb75385e4035a6027e7323ac0d91587c2fa83e44123d
ARG NODE_IMAGE=node:26.15.1-bookworm-slim@sha256:91800df00693b328158b9ed5ed77eb28d63afdba500fed37789eed57dc17e214
ARG RUST_IMAGE=rust:bookworm@sha256:2c873f08f668851095c2df73442a1a3097ba696d5a3ad46b05b52b69cf6b2e19
ARG RUNTIME_IMAGE=debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c

# Stage 0: Verified Bun binary source
FROM ${BUN_IMAGE} AS bun-source

# Stage 1: Build WebUI distribution bundle (unified Node.js LTS + Bun builder)
FROM ${NODE_IMAGE} AS webui-builder
WORKDIR /app
COPY --from=bun-source /usr/local/bin/bun /usr/local/bin/bun
COPY package.json ./
COPY webui/package.json ./webui/
RUN --mount=type=cache,id=cddm-bun-cache,target=/root/.bun/install/cache,sharing=locked \
    cd webui && (bun install --frozen-lockfile || bun install)
COPY webui ./webui
RUN cd webui && bun run build

# Stage 2: Build Rust release binaries (cddm, cddm-mcp, cddm-lsp)
FROM ${RUST_IMAGE} AS rust-builder
WORKDIR /usr/src/cddm

RUN --mount=type=secret,id=internal_ca,required=false \
    --mount=type=cache,id=cddm-apt-builder,target=/var/cache/apt,sharing=locked \
    echo "force-unsafe-io" > /etc/dpkg/dpkg.cfg.d/force-unsafe-io && \
    apt-get update -qq && \
    apt-get install -y --no-install-recommends \
      ca-certificates \
      pkg-config \
      libssl-dev && \
    if [ -s /run/secrets/internal_ca ]; then \
      cp /run/secrets/internal_ca /usr/local/share/ca-certificates/gt-internal-ca.crt && \
      update-ca-certificates; \
    fi && \
    rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock rust-toolchain.toml README.md ./
COPY crates ./crates
COPY --from=webui-builder /app/webui/dist ./webui/dist

RUN --mount=type=cache,id=cddm-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=cddm-cargo-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=cddm-cargo-target,target=/usr/src/cddm/target,sharing=locked \
    cargo build --release --locked \
      -p cddm-cli --bin cddm \
      -p cddm-mcp --bin cddm-mcp \
      -p cddm-lsp --bin cddm-lsp && \
    mkdir -p /out && \
    cp target/release/cddm target/release/cddm-mcp target/release/cddm-lsp /out/

# Stage 3: Minimal non-root production runtime container
FROM ${RUNTIME_IMAGE} AS runtime
LABEL org.opencontainers.image.title="CDDM" \
      org.opencontainers.image.description="Polyglot Code De-Duplication Meister & Architectural Governance Engine" \
      org.opencontainers.image.vendor="gt-dev" \
      org.opencontainers.image.source="https://git.gt-web-dev.com/gt-dev/cddm"

RUN --mount=type=cache,id=cddm-apt-runtime,target=/var/cache/apt,sharing=locked \
    echo "force-unsafe-io" > /etc/dpkg/dpkg.cfg.d/force-unsafe-io && \
    apt-get update -qq && \
    apt-get install -y --no-install-recommends \
      ca-certificates \
      git \
      curl && \
    rm -rf /var/lib/apt/lists/*

RUN groupadd --system --gid 1001 cddm && \
    useradd --system --uid 1001 --gid cddm --create-home --shell /bin/bash cddm

COPY --link --from=rust-builder /out/cddm /usr/local/bin/cddm
COPY --link --from=rust-builder /out/cddm-mcp /usr/local/bin/cddm-mcp
COPY --link --from=rust-builder /out/cddm-lsp /usr/local/bin/cddm-lsp

USER cddm
WORKDIR /workspace

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["curl", "-fsS", "http://127.0.0.1:8080/api/health"]

ENTRYPOINT ["/usr/local/bin/cddm"]
CMD ["serve", "--port", "8080", "--host", "0.0.0.0"]
