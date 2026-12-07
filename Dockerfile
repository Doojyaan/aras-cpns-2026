# Stage 1: Build React + Vite + Tailwind + GSAP frontend
FROM oven/bun:1-slim AS frontend-builder
WORKDIR /app/frontend
COPY frontend/package.json frontend/bun.lock ./
RUN bun install --frozen-lockfile
COPY frontend/ ./
RUN bun run build

# Stage 2: Build Rust Loco.rs backend (edition 2024 requires Rust 1.85+)
FROM rust:1-bookworm AS backend-builder
WORKDIR /app/backend
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY backend/config ./config
RUN cargo build --release --bin ruang-siap-cli

# Stage 3: Minimal production runtime
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user UID 1000 (required by Hugging Face Spaces)
RUN useradd -m -u 1000 user

WORKDIR /app/backend
COPY --from=backend-builder /app/backend/target/release/ruang-siap-cli /app/backend/ruang-siap-cli
COPY --from=backend-builder /app/backend/config /app/backend/config
COPY --from=frontend-builder /app/frontend/dist /app/frontend/dist
COPY data /app/data

# Remove any local SQLite files if accidentally copied and ensure UID 1000 owns /app
RUN rm -f /app/data/*.db /app/data/*.db-wal /app/data/*.db-shm \
    && chown -R user:user /app

USER user

ENV LOCO_ENV=production
ENV PORT=7860
ENV DATABASE_URL=sqlite:///app/data/ruang_siap.db?mode=rwc
ENV SEED_ADIT_NICKNAME=Adit
ENV SEED_PARTNER_NICKNAME=Debby

EXPOSE 7860
CMD ["/app/backend/ruang-siap-cli", "start"]
