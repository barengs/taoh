# syntax=docker/dockerfile:1

# --- Stage 1: Build Frontend Assets (React 19 + Redux + Tailwind v4 + Vite Plus) ---
FROM node:24-slim AS frontend
WORKDIR /app

COPY package.json package-lock.json* ./
RUN npm ci || npm install

COPY tsconfig.json vite.config.ts ./
COPY vite ./vite
COPY resources ./resources
COPY public ./public
RUN npm run build

# --- Stage 2: Build Rust Release Binary ---
FROM rust:1-bookworm AS backend
WORKDIR /app

COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
RUN cargo build --release --locked || cargo build --release

# --- Stage 3: Minimal Non-Root Runtime Image ---
FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --shell /usr/sbin/nologin taoh

COPY --from=backend /app/target/release/* /tmp/bin/
RUN set -eu; \
    BIN="$(find /tmp/bin -maxdepth 1 -type f -executable ! -name '*.so' | head -n 1)"; \
    cp "$BIN" /usr/local/bin/app; \
    rm -rf /tmp/bin

COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views

RUN mkdir -p storage/app storage/logs && chown -R taoh:taoh /app
USER taoh

ENV APP_ENV=production
ENV APP_DEBUG=false
ENV HOST=0.0.0.0
ENV PORT=8000

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1

CMD ["app", "serve"]
