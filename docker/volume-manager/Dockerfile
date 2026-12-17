# Atomic volume-manager image (Phase 0.6): editor, CLI, and forma.
# 3OS is not linked; compose runs a stub sidecar from the same image.

FROM rust:1-bookworm AS build
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends \
        cmake pkg-config \
    && rm -rf /var/lib/apt/lists/*
COPY . .
ENV ATOMIC_REPO_ROOT=/src
RUN cargo build --release -p forma-cli --manifest-path tools/forma/Cargo.toml \
    && cargo build --release -p atomic-editor -p atomic-cli -p atomic-mcp

# Ubuntu 26.04 matches AtomicUbuntu. Kisak's Mesa build includes Dozen (Vulkan on
# D3D12), which is how WSL exposes the RTX as a discrete Vulkan device. Debian's
# mesa-vulkan-drivers package does not ship that driver.
FROM ubuntu:26.04
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates \
        software-properties-common \
        gnupg \
    && add-apt-repository -y ppa:kisak/kisak-mesa \
    && apt-get update && apt-get install -y --no-install-recommends \
        libvulkan1 \
        mesa-vulkan-drivers \
        vulkan-tools \
        libxkbcommon0 \
        libwayland-client0 \
        libx11-6 \
        libxcursor1 \
        libxi6 \
        libxrandr2 \
        libxkbcommon-x11-0 \
        libxcb1 \
        pulseaudio-utils \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/atomic-editor /usr/local/bin/atomic-editor
COPY --from=build /src/target/release/atomic /usr/local/bin/atomic
COPY --from=build /src/target/release/atomic-mcp /usr/local/bin/atomic-mcp
COPY --from=build /src/tools/forma/target/release/forma /usr/local/bin/forma
COPY docker/volume-manager/atomic-entrypoint.sh /usr/local/bin/atomic-entrypoint
COPY docker/volume-manager/threeos-stub.sh /usr/local/bin/threeos-stub
COPY docker/volume-manager/usd-watch.sh /usr/local/bin/usd-watch
RUN chmod +x /usr/local/bin/atomic-entrypoint /usr/local/bin/threeos-stub /usr/local/bin/usd-watch
ENV FORMA_BIN=/usr/local/bin/forma \
    ATOMIC_DATA_DIR=/data \
    ATOMIC_USD_DIR=/data/usd \
    THREEOS_KERNEL_PATH= \
    ATOMIC_PROJECT=/workspace/devlog/samples/example.3vplproj
WORKDIR /workspace
CMD ["/usr/local/bin/atomic-entrypoint"]
