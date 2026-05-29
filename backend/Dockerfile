# ── Stage 1: build ────────────────────────────────────────────────────────────
FROM rust:1.82-slim AS builder

WORKDIR /app

# Copy manifests first so dependency compilation is a separate cached layer.
# Rebuilding only happens when Cargo.toml / Cargo.lock change.
COPY Cargo.toml Cargo.lock ./

# Compile dependencies with a throwaway main, then delete the stub artefacts
# so Cargo doesn't skip recompilation of the real binary on the next step.
RUN mkdir src \
 && echo 'fn main(){}' > src/main.rs \
 && cargo build --release \
 && rm -f target/release/deps/backend* target/release/backend

# Bring in the real source and do the final compile
COPY src/ src/
RUN cargo build --release

# ── Stage 2: runtime ──────────────────────────────────────────────────────────
FROM debian:bookworm-slim

# ca-certificates is needed by reqwest (rustls) when making outbound HTTPS
# requests (e.g. the SSRF endpoint, V-016).
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/backend .

EXPOSE 3000

# Defaults — override in the ECS task definition or docker-compose.
# JWT_SECRET intentionally left as the weak value (V-001).
ENV MONGODB_URI=mongodb://localhost:27017 \
    JWT_SECRET=secret

CMD ["./backend"]
