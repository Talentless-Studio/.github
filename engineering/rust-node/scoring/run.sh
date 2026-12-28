#!/usr/bin/env bash
# NODES="/path/to/node24 /path/to/node26" ./run.sh compares several Node versions.
# Prints: runtime, variant, microseconds per 600 records (median, best, worst of 11 rounds), checksum.
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d "${TMPDIR:-/tmp}/scoring.XXXXXX")
trap 'rm -rf "$work"' EXIT
node data.mjs > "$work/data.txt"
CARGO_TARGET_DIR="$work/target" cargo build -q --release
for node in ${NODES:-node}; do "$node" bench.mjs "$work/data.txt"; done
"$work/target/release/scoring" "$work/data.txt"
