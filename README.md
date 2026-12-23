# oxc-resolver-blood

Blood port of the core [`oxc_resolver`](https://github.com/oxc-project/oxc-resolver) module resolution algorithm, with a 1:1 parity suite and a release-mode benchmark against the official Rust crate.

The Blood resolver implements relative, absolute, and bare package specifiers (including scoped packages and subpaths), `node_modules` upward walks, pnpm-style symlink realpath, `package.json` `exports` / `imports` / `main` / `module`, TypeScript and JavaScript extensions, directory `index.*` files, and `tsconfig.json` `paths` plus `baseUrl`. Filesystem access goes through Blood's `std.sys.Fs` effect so unit tests can run on `std.sys.MemFs`.

## Versions tested

| Tool | Version |
|---|---|
| Blood | `blood 0.0.20 (#46d1449e, store vintage #c0ae8ad1)` |
| `oxc_resolver` crate | `11.25.1` |
| rustc / cargo | `1.100.1` |

## Environment

Measured on this machine:

- OS: Ubuntu 24.04.5 LTS, Linux 6.12.120+ x86_64
- CPU: Intel(R) Xeon(R) Processor, 4 cores
- Date: 2026-12-23

## Build

Install Blood and a Rust toolchain that can compile `oxc_resolver` 11.25.1 (MSRV 1.95):

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh && sh install.sh
export PATH="$HOME/.blood/bin:$PATH"
blood --version
rustc --version
```

Build both resolvers in release mode:

```sh
blood build -o oxc-resolver-blood
cargo build --release --manifest-path bench/rust-oxc-resolver/Cargo.toml
```

## CLI

```sh
./oxc-resolver-blood resolve --dir /abs/project/src --tsconfig /abs/project/tsconfig.json ./util
./oxc-resolver-blood batch --dir /tmp/oxc-resolver-blood-corpus --queries fixtures/queries.txt --tsconfig /tmp/oxc-resolver-blood-corpus/app/tsconfig.json
./oxc-resolver-blood bench --dir /tmp/oxc-resolver-blood-corpus --queries fixtures/queries.txt --tsconfig /tmp/oxc-resolver-blood-corpus/app/tsconfig.json --iters 1000 --warm
```

Pass `--require` to use `["node", "require"]` instead of the default ESM conditions `["node", "import"]`.

Both CLIs share the same query file format: `from_dir<TAB>specifier`, with `from_dir` relative to the corpus root.

## Tests and parity

```sh
blood test
bash scripts/parity.sh
```

`scripts/parity.sh` regenerates the corpus at `/tmp/oxc-resolver-blood-corpus` (kept outside the Blood package because the Blood loader reads only regular files), runs both batch CLIs for `import` and `require`, and requires identical resolved paths and identical failures.

Parity on this machine after the last run:

| Conditions | Identical paths | Identical failures | Mismatches |
|---|---|---|---|
| `node`, `import` | 22 | 3 | 0 |
| `node`, `require` | 22 | 3 | 0 |

The corpus covers nested `node_modules`, scoped packages, conditional `exports`, `#imports` including a `*` pattern, `tsconfig.json` `paths` / `baseUrl`, a pnpm-style symlink, TypeScript / ESM / CJS / JSON files, and not-found cases.

## Benchmarks

`scripts/bench.sh` builds nothing by itself; build both release binaries first, then:

```sh
ITERS=1000 bash scripts/bench.sh
```

Cold mode creates a fresh resolver / clears the Blood cache on every iteration. Warm mode primes the cache once, then repeats the same 25 queries. Numbers below are from the published run on this machine (`results/bench-published.txt`): 25 queries × 1000 iterations = 25000 resolutions.

| Mode | Blood elapsed | Blood ops/sec | Rust `oxc_resolver` elapsed | Rust ops/sec |
|---|---|---|---|---|
| Cold / uncached | 299.600 ms | 83444.7 | 218.566 ms | 114382.1 |
| Warm / cached | 199.171 ms | 125520.5 | 30.777 ms | 812282.4 |

| Binary | Size |
|---|---|
| Blood `oxc-resolver-blood` | 411992 bytes |
| Rust `rust-oxc-resolver` | 1347120 bytes |

ops/sec is `resolved / (elapsed_ns / 1e9)` from the measured nanosecond totals. Earlier shorter runs are kept in `results/bench.txt` and `results/bench-rerun.txt`.

## Layout

- `*.blood` — Blood resolver, CLI, and unit tests
- `bench/rust-oxc-resolver/` — official `oxc_resolver` 11.25.1 harness
- `fixtures/queries.txt` — shared query list
- `scripts/generate_fixtures.py` — corpus generator
- `scripts/parity.sh` / `scripts/bench.sh` — parity and benchmark drivers
