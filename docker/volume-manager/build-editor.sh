#!/bin/bash
set -eux
docker run --rm \
  -v /mnt/f/Atomic:/src \
  -v atomic-cargo-reg:/usr/local/cargo/registry \
  -v atomic-cargo-target:/target \
  -e CARGO_TARGET_DIR=/target \
  -w /src \
  rust:1-bookworm \
  cargo build --release -p atomic-editor
cid=$(docker create -v atomic-cargo-target:/target rust:1-bookworm)
docker cp "$cid:/target/release/atomic-editor" /tmp/atomic-editor
docker rm "$cid"
docker cp /tmp/atomic-editor atomic-atomic-editor-1:/usr/local/bin/atomic-editor
docker restart atomic-atomic-editor-1
docker top atomic-atomic-editor-1
