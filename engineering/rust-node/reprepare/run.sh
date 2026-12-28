#!/usr/bin/env bash
# Prints: rusqlite, SQLite, QPSG, query, median us per call of 3 rounds, re-prepares in 300 000 calls, checksum.
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d "${TMPDIR:-/tmp}/reprepare.XXXXXX")
trap 'rm -rf "$work"' EXIT
for v in ${VERSIONS:-0.40.1 0.42.0 0.44.0}; do
    mkdir -p "$work/$v"
    cp -R src "$work/$v/"
    sed "s/RUSQLITE/$v/" Cargo.toml.in > "$work/$v/Cargo.toml"
    # builds side by side, measurements one after another
    CARGO_TARGET_DIR="$work/$v/target" cargo build -q --release --manifest-path "$work/$v/Cargo.toml" &
done
wait
for v in ${VERSIONS:-0.40.1 0.42.0 0.44.0}; do
    "$work/$v/target/release/reprepare" | sed "s/^/$v	/"
done
