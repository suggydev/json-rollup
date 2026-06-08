# json-rollup

Merge thousands of JSON files in milliseconds.

[![Demo GIF](https://via.placeholder.com/800x400?text=GIF+showing+json-rollup+in+action)]

## Install

```bash
cargo install json-rollup
```

## Usage

```bash
# Merge all JSON files in a directory into one object
json-rollup ./data --out merged.json

# Force array mode (concatenate all arrays)
json-rollup ./data --array --out all.json

# Force object mode (deep merge all objects)
json-rollup ./data --object --out combined.json

# Strict mode: fail on type conflicts instead of coercing
json-rollup ./data --strict --out merged.json

# Brew some coffee while you wait
json-rollup ./data --coffee --out merged.json
```

## Features

- **Parallel processing** — reads and parses files in parallel using `rayon`.
- **Auto-schema detection** — automatically detects whether to merge as objects or arrays.
- **Conflict resolution** — smart defaults: prefers objects > arrays > strings > numbers > bools > null.
- **Insertion order preservation** — uses `IndexMap` to keep key order stable.
- **Single binary** — zero runtime dependencies beyond the OS.

## How it works

1. Recursively walks directories and collects `.json` files.
2. Parses every file in parallel with `serde_json`.
3. If all roots are objects → deep merge (nested objects merge, arrays concatenate).
4. If all roots are arrays → concatenate into one big array.
5. If mixed → errors with a suggestion to use `--array` or `--object`.

## Contributing

Found a JSON that breaks the merger? Please send a PR with that file. I love pain.

## License

MIT OR Apache-2.0
