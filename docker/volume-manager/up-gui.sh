#!/bin/bash
set -eux
echo "DISPLAY=${DISPLAY-<unset>}"
echo "WAYLAND_DISPLAY=${WAYLAND_DISPLAY-<unset>}"
echo "XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR-<unset>}"
ls /tmp/.X11-unix || true
cd /mnt/f/Atomic
docker compose -f docker-compose.prototype.yml --profile gui up -d atomic-editor
sleep 6
docker compose -f docker-compose.prototype.yml --profile gui logs atomic-editor
