#!/bin/sh
set -eu
echo "3OS not linked until 0.7"
echo "THREEOS_KERNEL_PATH=${THREEOS_KERNEL_PATH:-unset}"
touch /tmp/threeos-stub.healthy
while true; do
    sleep 3600
done
