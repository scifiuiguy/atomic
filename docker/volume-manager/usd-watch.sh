#!/bin/sh
set -eu
dir="${ATOMIC_USD_DIR:-/data/usd}"
mkdir -p "$dir"
echo "usd watch: $dir"
seen=$(mktemp)
touch "$seen"
while true; do
    find "$dir" -type f | sort > "$seen.next"
    new=$(comm -13 "$seen" "$seen.next" || true)
    if [ -n "$new" ]; then
        echo "usd watch: new files"
        printf '%s\n' "$new"
    fi
    mv "$seen.next" "$seen"
    sleep 2
done
