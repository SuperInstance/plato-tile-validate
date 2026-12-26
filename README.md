# plato-tile-validate

The gatekeeper: checks a tile before it enters the knowledge base.

## Install

```sh
cargo add plato-tile-validate
```

## Usage

```rust
use plato_tile_validate::{TileInput, TileValidator};

let mut validator = TileValidator::with_defaults();
validator.register_existing("t0", "Water boils at 100 C at sea level.");

let tile = TileInput {
    id: "t1".into(),
    content: "Water boils at 100 C at sea level.".into(),
    confidence: 0.9,
    domain: "physics".into(),
    created_at: 1_000,
    refreshed_at: 0,
    usage_count: 0,
    success_rate: 0.0,
    tags: vec![],
};
let result = validator.validate_at(&tile, 2_000);
assert!(!result.accepted); // a duplicate
```

Six checks: confidence, content length, freshness, usage, domain and word overlap with known tiles. Every check must pass. Times are Unix seconds. The overlap check compares words, not meaning.

## Version history

- 0.2.0 (see crates.io): a failed check rejects the tile; times are read as timestamps.
- 0.1.0: first release.

## License

MIT
