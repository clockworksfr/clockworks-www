# Build context: repository root
#   docker build -f .docker/deploy/Dockerfile -t clockworks-www2 .

# ---- Build: compile the Dioxus web app to static files ----
FROM rust:1.100.1-slim-trixie AS build

# Keep in sync with the dioxus version in Cargo.lock.
# Prebuilt dx binary from the official release (compiling it needs too much RAM/time on the VPS).
ARG DX_VERSION=0.7.3
ARG DX_SHA256=f274f22d7ed0382d638759cc00b5b7c011457829e83011052ca191c7879f7a0e

# Limit parallel rustc jobs to keep peak memory low on the shared VPS
ENV CARGO_BUILD_JOBS=2

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && rustup target add wasm32-unknown-unknown \
 && curl -fsSL -o /tmp/dx.tar.gz \
      "https://github.com/DioxusLabs/dioxus/releases/download/v${DX_VERSION}/dx-x86_64-unknown-linux-gnu.tar.gz" \
 && echo "${DX_SHA256}  /tmp/dx.tar.gz" | sha256sum -c - \
 && tar -xzf /tmp/dx.tar.gz -C /usr/local/bin dx \
 && rm /tmp/dx.tar.gz \
 && dx --version

WORKDIR /app
COPY . .
RUN dx bundle --release --platform web

# ---- Runtime: serve the static bundle with nginx ----
FROM nginx:1.30-alpine

COPY .docker/deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/target/dx/clockworks-www2/release/web/public /usr/share/nginx/html

EXPOSE 80
