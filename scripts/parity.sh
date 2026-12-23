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
mkdir -p "$ROOT/results"
"$BLOOD_BIN" batch --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" > "$ROOT/results/blood-import.txt"
"$RUST_BIN" batch --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" > "$ROOT/results/rust-import.txt"
"$BLOOD_BIN" batch --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" --require > "$ROOT/results/blood-require.txt"
"$RUST_BIN" batch --dir "$CORPUS" --queries "$QUERIES" --tsconfig "$TSCONFIG" --require > "$ROOT/results/rust-require.txt"

python3 - <<'PY'
from pathlib import Path

def load(path):
    rows = []
    for line in Path(path).read_text().splitlines():
        parts = line.split("\t")
        spec = parts[0]
        kind = parts[1] if len(parts) > 1 else ""
        value = parts[2] if len(parts) > 2 else ""
        rows.append((spec, kind, value))
    return rows

def compare(label, blood_path, rust_path):
    blood = load(blood_path)
    rust = load(rust_path)
    if len(blood) != len(rust):
        raise SystemExit(f"{label}: query count mismatch blood={len(blood)} rust={len(rust)}")
    mismatches = []
    ok = 0
    err = 0
    for (bs, bk, bv), (rs, rk, rv) in zip(blood, rust):
        if bs != rs:
            mismatches.append(f"specifier mismatch {bs!r} vs {rs!r}")
            continue
        b_ok = bk == "OK"
        r_ok = rk == "OK"
        if b_ok and r_ok:
            if Path(bv).resolve() != Path(rv).resolve() and bv != rv:
                mismatches.append(f"{bs}: path blood={bv} rust={rv}")
            else:
                ok += 1
        elif (not b_ok) and (not r_ok):
            err += 1
        else:
            mismatches.append(f"{bs}: blood={bk}:{bv} rust={rk}:{rv}")
    print(f"{label}: {ok} identical paths, {err} identical failures, {len(mismatches)} mismatches")
    for m in mismatches:
        print("  ", m)
    return mismatches

root = Path(__file__).resolve().parents[1] if "__file__" in dir() else Path(".")
# parity.sh runs this snippet from the repo; keep results next to the scripts.
root = Path(".").resolve()
m1 = compare("import", root/"results/blood-import.txt", root/"results/rust-import.txt")
m2 = compare("require", root/"results/blood-require.txt", root/"results/rust-require.txt")
if m1 or m2:
    raise SystemExit(1)
print("parity: pass")
PY
