#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
python3 scripts/generate_fixtures.py
BLOOD_BIN="${BLOOD_BIN:-$ROOT/oxc-resolver-blood}"
RUST_BIN="${RUST_BIN:-$ROOT/bench/rust-oxc-resolver/target/release/rust-oxc-resolver}"
CORPUS="/tmp/oxc-resolver-blood-corpus"
QUERIES="$ROOT/fixtures/queries.txt"
TSCONFIG="$CORPUS/app/tsconfig.json"
ITERS="${ITERS:-200}"
mkdir -p "$ROOT/results"

echo "binary_size_blood_bytes=$(stat -c%s "$BLOOD_BIN")"
echo "binary_size_rust_bytes=$(stat -c%s "$RUST_BIN")"

echo "== blood cold =="
"$BLOOD_BIN" bench --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" --iters "$ITERS"
echo "== rust cold =="
"$RUST_BIN" bench --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" --iters "$ITERS"
echo "== blood warm =="
"$BLOOD_BIN" bench --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" --iters "$ITERS" --warm
echo "== rust warm =="
"$RUST_BIN" bench --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" --iters "$ITERS" --warm
