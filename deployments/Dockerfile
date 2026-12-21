# OpenDPP Appliance - Alpine Linux
# Multi-stage build: compile Rust engine and Go API, then assemble appliance

# --- Stage 1: Rust engine ---
FROM rust:1.97-alpine3.20 AS rust-builder
RUN apk add --no-cache musl-dev pkgconfig build-base
WORKDIR /build/engine
COPY engine/Cargo.toml engine/Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release
COPY engine/src ./src
RUN cargo build --release

# --- Stage 2: Go API ---
FROM golang:1.26-alpine3.20 AS go-builder
WORKDIR /build/control-plane
COPY control-plane/go.mod control-plane/go.sum ./
RUN go mod download
COPY control-plane/ ./
RUN go build -o openvcp-manager ./manager/main.go

# --- Stage 3: Alpine appliance ---
FROM alpine:3.20

# OpenVCP OS base packages
RUN apk add --no-cache \
    postgresql-client \
    openrc \
    ca-certificates \
    tzdata \
    && rm -rf /var/cache/apk/*

# OpenDPP directories
RUN mkdir -p \
    /etc/opendpp \
    /var/lib/opendpp \
    /var/log/opendpp \
    /run/opendpp \
    /usr/libexec/opendpp \
    /usr/share/opendpp

# Copy Rust engine binary
COPY --from=rust-builder /build/engine/target/release/opendpp-engine \
    /usr/libexec/opendpp/opendpp-engine

# Copy Go manager binary
COPY --from=go-builder /build/control-plane/openvcp-manager \
    /usr/libexec/opendpp/openvcp-manager

# Copy OS release identification
COPY os/alpine/os-release /usr/lib/os-release
RUN ln -sf ../usr/lib/os-release /etc/os-release

# OpenRC init scripts
COPY os/alpine/openrc/* /etc/init.d/
RUN chmod +x /etc/init.d/*

# Create openvcp user/group
RUN addgroup -S openvcp && adduser -S openvcp -G openvcp -h /var/lib/opendpp

# Set ownership
RUN chown -R openvcp:openvcp /var/lib/opendpp /var/log/opendpp /run/opendpp

# Expose API port
EXPOSE 8084

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s \
    CMD wget --no-verbose --tries=1 --spider http://127.0.0.1:8084/health/live || exit 1

# Start OpenRC and services
CMD ["/sbin/init"]