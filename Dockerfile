# syntax=docker/dockerfile:1

FROM node:24-slim AS frontend
WORKDIR /src/frontend
COPY frontend/package.json frontend/package-lock.json frontend/.npmrc ./
# "prepare" runs svelte-kit sync, which needs the sources; the build does it.
RUN npm ci --ignore-scripts
COPY frontend/ ./
RUN npm run build

FROM rust:1.100-slim-trixie AS backend
WORKDIR /src/backend
# Migrations, the card template and fonts are embedded in the binary at compile time.
COPY backend/Cargo.toml backend/Cargo.lock backend/build.rs ./
COPY backend/migrations/ ./migrations/
COPY backend/templates/ ./templates/
COPY backend/fonts/ ./fonts/
COPY backend/src/ ./src/
# Cache mounts keep compiled dependencies between builds. They are not part of
# the image, so the binary has to be copied out.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/backend/target \
    cargo build --release --locked \
    && cp target/release/kerst-backend /kerst-backend

FROM debian:trixie-slim
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin kerst \
    && install -d -o kerst -g kerst -m 0700 /data
COPY --from=backend /kerst-backend /usr/local/bin/kerst-backend
COPY --from=frontend /src/frontend/build /srv/www
ENV STATIC_DIR=/srv/www DATABASE_PATH=/data/kerst.db PORT=8080
USER kerst
VOLUME /data
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/kerst-backend"]
