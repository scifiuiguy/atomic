# WSL2 + Docker Engine for the Phase 0.6 volume manager

The gate host is **Windows + Ubuntu on WSL2 + Docker Engine inside that Ubuntu**. Docker Desktop is not the daemon for this phase. The Ubuntu virtual disk lives on **F:** so image layers and build caches do not fill C:.

CloudXR to Quest does **not** use this display path. WSLg is only so `atomic-editor` can open a window on the Windows desktop while we bring the container up.

## What is installed where

| Piece | Location |
| --- | --- |
| Ubuntu distro `AtomicUbuntu` | `F:\WSL\AtomicUbuntu` (virtual disk) |
| Docker data | Inside that distro (`/var/lib/docker` on the virtual disk) |
| Repo you edit | `F:\Atomic` |
| USD exchange folder | `F:\Atomic\.atomic\usd-exchange` (gitignored) |

`F:\Atomic` stays the Cursor checkout. Compose bind-mounts it into the container as `/workspace`.

## One-time Windows setup

1. Confirm the NVIDIA driver is current (this machine: RTX 3070 Laptop). WSL2 uses the **Windows** driver; do not install a separate Linux NVIDIA kernel driver inside Ubuntu.
2. Install the distro onto F: (from PowerShell):

```powershell
wsl --install -d Ubuntu --name AtomicUbuntu --location F:\WSL\AtomicUbuntu --no-launch --version 2
wsl -d AtomicUbuntu
```

The distro’s login is **`atomic`** (passwordless sudo for this dev image). Set a password with `sudo passwd atomic` when you want one. Helper scripts: `docker/volume-manager/setup-atomic-ubuntu.sh` and `install-docker.sh`.

3. In Ubuntu, Docker Engine and the NVIDIA container toolkit:

```bash
curl -fsSL https://get.docker.com | sudo sh
sudo usermod -aG docker "$USER"
# log out of the distro and back in so the docker group applies
curl -fsSL https://nvidia.github.io/libnvidia-container/gpgkey | sudo gpg --dearmor -o /usr/share/keyrings/nvidia-container-toolkit-keyring.gpg
curl -fsSL https://nvidia.github.io/libnvidia-container/stable/deb/nvidia-container-toolkit.list | \
  sed 's#deb https://#deb [signed-by=/usr/share/keyrings/nvidia-container-toolkit-keyring.gpg] https://#g' | \
  sudo tee /etc/apt/sources.list.d/nvidia-container-toolkit.list
sudo apt-get update && sudo apt-get install -y nvidia-container-toolkit
sudo nvidia-ctk runtime configure --runtime=docker
sudo systemctl restart docker
nvidia-smi
docker run --rm --gpus all nvidia/cuda:12.4.1-base-ubuntu22.04 nvidia-smi
```

`nvidia-smi` inside Ubuntu must name the RTX 3070. The CUDA smoke container uses the `nvidia` runtime (`--runtime=nvidia`), not `docker run --gpus all`. On this laptop `--gpus all` asks Docker for an AMD CDI spec that is not installed (the integrated GPU) and fails even when the NVIDIA runtime works.

WSLg paths inside the editor service are fixed to `/mnt/wslg` (`DISPLAY=:0`, `XDG_RUNTIME_DIR=/mnt/wslg/runtime-dir`). Do not pass the Ubuntu user's `XDG_RUNTIME_DIR` (`/run/user/1000`) into the container; that socket is not mounted. Leave `WAYLAND_DISPLAY` unset. With it set, this winit build connects to Wayland and never opens a window. `WINIT_UNIX_BACKEND=x11` selects XWayland so the image stays inside the Windows frame. The image needs `libxcursor1`, `libxi6`, `libxrandr2`, and `libxkbcommon-x11-0` along with `libx11-6`.

**Vulkan.** WSL exposes the RTX through Direct3D 12 (`/dev/dxg`). Ubuntu's own `mesa-vulkan-drivers` has no Dozen ICD, so `vulkaninfo` lists llvmpipe only. Install Kisak's Mesa, which includes Dozen:

```bash
sudo add-apt-repository -y ppa:kisak/kisak-mesa
sudo apt update
sudo apt install -y mesa-vulkan-drivers
```

`dpkg -L mesa-vulkan-drivers | grep dzn` should list `libvulkan_dzn.so` and `dzn_icd.json`. The editor image is Ubuntu 26.04 with that same PPA. Compose sets `MESA_D3D12_DEFAULT_ADAPTER_NAME=NVIDIA`, `VK_DRIVER_FILES` to the Dozen ICD, and `LD_LIBRARY_PATH=/usr/lib/wsl/lib` so Dozen can load `libd3d12.so`. The editor allows that adapter because Dozen reports Vulkan conformance 0. `wgpu adapter:` must name the RTX (`device_type=DiscreteGpu`).

## CPU share

`atomic-editor` is limited to **2 CPUs** in `docker-compose.prototype.yml` so the container does not starve later Windows VM guests on the same host. Raise `cpus` only if a build is CPU-bound and no VM is running.

## Run the stack

From the repo root inside Ubuntu (`cd /mnt/f/Atomic`):

```bash
export ATOMIC_PROJECT=/workspace/devlog/samples/example.3vplproj   # optional override
docker compose -f docker-compose.prototype.yml --profile gui up --build
```

- `threeos-stub` logs `3OS not linked until 0.7` and stays healthy. `THREEOS_KERNEL_PATH` is reserved and unused.
- `usd-watch` logs `usd watch: new files` when a file appears under `.atomic/usd-exchange`.
- `atomic-editor` opens a WSLg window. Its log line `wgpu adapter:` must include the NVIDIA GPU name (`device_type=DiscreteGpu`). `Vulkan` via `llvmpipe` does not pass the gate.
- The editor listens on `9876`. `{"op":"pinch"}` flashes the window and plays a beep (`paplay`). Cursor's MCP server is `docker exec -i atomic-atomic-editor-1 atomic-mcp`, which forwards graph tools to that socket. A tool call turns the clear color green for a few seconds.

Stop with Ctrl+C, or `docker compose -f docker-compose.prototype.yml --profile gui down`.

## Tag rule

`v0.6.0` was tagged after this compose session showed the WSLg window and `wgpu adapter:` named the RTX 3070 with `device_type=DiscreteGpu`.
