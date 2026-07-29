<a id="top"></a>
<div align="center">

<img src="assets/banner.svg" alt="json-rollup" width="900"/>

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-DEA584?style=for-the-badge&logo=rust&logoColor=white)](https://rustlang.org)
[![CI](https://img.shields.io/github/actions/workflow/status/suggydev/json-rollup/ci.yml?branch=main&style=for-the-badge&label=CI)](https://github.com/suggydev/json-rollup/actions)
[![License](https://img.shields.io/badge/License-MIT-7C4DFF?style=for-the-badge)](LICENSE)
[![Tests](https://img.shields.io/badge/Unit%20tests-8-00E5FF?style=for-the-badge)](src)

**Merge thousands of JSON files in milliseconds — parallel, order-preserving, conflict-aware.**

</div>

---

## Features

| | |
|---|---|
| ⚡ **Parallel pipeline** | Files are read and parsed in parallel with `rayon` |
| 🧠 **Auto-schema detection** | Objects → deep merge, arrays → concat, mixed → helpful error |
| 🥊 **Conflict resolution** | Ranked coercion (object > array > string > number > bool > null) or `--strict` |
| 🔤 **Stable key order** | `IndexMap` preserves insertion order across merges |
| 📦 **Single binary** | Zero runtime dependencies |

## Install

```bash
# straight from this repo
cargo install --git https://github.com/suggydev/json-rollup

# or from source
git clone https://github.com/suggydev/json-rollup && cd json-rollup
cargo build --release   # → target/release/json-rollup
```

## Usage

```bash
# try it on the bundled examples
json-rollup ./examples --out merged.json

# deep-merge every .json in ./data (recursive)
json-rollup ./data --out merged.json

# force array concatenation / object deep-merge
json-rollup ./data --array  --out all.json
json-rollup ./data --object --out combined.json

# fail loudly on type conflicts instead of coercing
json-rollup ./data --strict --out merged.json
```

`examples/users-1.json` + `examples/users-2.json` merge into:

```json
{
  "app": "rollup-demo",
  "tags": ["a", "b", "c"],
  "limits": { "rps": 100, "burst": 20 },
  "debug": false,
  "owner": "suggy"
}
```

## How it works

1. **Collect** — recursively walks input paths for `.json` files (`walkdir`).
2. **Parse** — every file parsed in parallel (`rayon` + `serde_json`).
3. **Infer** — all objects → deep merge; all arrays → concat; mixed → error with a hint.
4. **Merge** — nested objects merge recursively, arrays concatenate, scalars: later wins; type conflicts resolve by rank or fail under `--strict`.

## Development

```bash
cargo test    # 8 unit tests (merger, schema)
cargo clippy  # lints
```

## License

MIT — see [LICENSE](LICENSE).
