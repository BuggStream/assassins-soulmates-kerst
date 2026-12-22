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
COPY backend/Cargo.toml backend/Cargo.lock ./
# Compile the libraries with an empty app, so this slow step is only repeated
# when they change.
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked \
    && rm -r src
# Migrations, the card template and fonts are embedded in the binary at compile time.
COPY backend/build.rs ./
COPY backend/migrations/ ./migrations/
COPY backend/templates/ ./templates/
COPY backend/fonts/ ./fonts/
COPY backend/src/ ./src/
# Cargo goes by timestamps: the sources must be newer than the empty app.
RUN touch src/main.rs src/lib.rs \
    && cargo build --release --locked \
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
