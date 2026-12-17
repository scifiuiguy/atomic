#!/bin/sh
set -eu
echo "atomic-editor: ATOMIC_DATA_DIR=${ATOMIC_DATA_DIR:-unset}"
echo "atomic-editor: ATOMIC_PROJECT=${ATOMIC_PROJECT:-unset}"
echo "atomic-editor: THREEOS_KERNEL_PATH=${THREEOS_KERNEL_PATH:-unset}"
echo "atomic-editor: FORMA_BIN=${FORMA_BIN:-unset}"
exec atomic-editor "${ATOMIC_PROJECT:?set ATOMIC_PROJECT to a .3vplproj inside the container}"
