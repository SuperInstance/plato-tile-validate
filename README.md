# plato-tile-validate

Six gates a knowledge tile must pass before it enters the store:
confidence, content length, freshness, usage quality, domain format, and
word-overlap similarity against already-known tiles. Every gate must
pass and the mean gate score must reach an acceptance threshold. The
checks are arithmetic on tile metadata and word sets — nothing here
judges whether the tile's content is *true*.

```toml
[dependencies]
plato-tile-validate = "0.2.1"
```

## Why it exists

What cheap, deterministic filter keeps malformed, stale, and duplicate
tiles out of a knowledge base, before more expensive scoring runs? This
crate is that filter. The negative space: no semantic similarity
(rephrased duplicates pass), no truth checking, no storage, no ranking.
For the full lifecycle (validate/score/dedup/store as pipeline stages on
one `Tile` type) use
[plato-tile-core](https://github.com/SuperInstance/plato-tile-core);
for retrieval over accepted tiles use
[plato-tile-search](https://github.com/SuperInstance/plato-tile-search).

## Theory

A `TileInput` carries `id`, `content`, `confidence`, `domain`,
`created_at`/`refreshed_at` (Unix seconds), `usage_count`,
`success_rate`, and `tags` (tags are carried but no gate reads them).
Defaults (`ValidationConfig::default`): min confidence 0.3, content
10–100 000 chars, freshness window 7 days, min success rate 0, min usage
0, similarity threshold 0.9, acceptance threshold 0.6.

The six gates, each returning `ValidationCheck { name, passed, score,
reason }` with score in $\[0,1]$:

1. **confidence**: passes iff $0.3 \le$ confidence $\le 1$ (out-of-range
   and NaN fail). Score 1 on pass, else confidence/0.3 capped at 1.
2. **content_length**: character count (Unicode scalar values, not
   bytes) within \[10, 100 000].
3. **freshness**: age = `now − refreshed_at` (or `created_at` when
   `refreshed_at = 0`) must be ≤ window. A future timestamp fails.
   `validate` reads the system clock; `validate_at(tile, now)` takes
   time as an argument and is the deterministic form.
4. **usage_quality**: a tile with `usage_count = 0` always passes
   (new tiles have no track record). Otherwise usage and success rate
   must meet their minima, success rate within $\[0,1]$.
5. **domain_format**: non-empty after trimming, at most 100 bytes.
   Any string qualifies — `"physics"` and `"asdf"` are equally valid.
6. **similarity**: Jaccard similarity of lowercased word sets,
   $|A\cap B|/|A\cup B|$, against every tile registered with
   `register_existing`; passes iff the maximum is *strictly below* 0.9.
   Words are alphanumeric runs; punctuation-only text falls back to
   whitespace tokens. Two empty word sets score similarity 1.0.

**Acceptance**: `accepted = (all gates pass) && (mean score ≥ 0.6)`.
Since a passing gate can still score below 1 (similarity score is
$1 - \text{max similarity}$), a tile can pass every gate and still be
rejected on the mean — with defaults, a tile at similarity 0.89 scores
0.11 on that gate and needs the other five at 1.0 to average 0.85.

## Worked example

```rust
use plato_tile_validate::{TileInput, TileValidator};

let mut validator = TileValidator::with_defaults();
validator.register_existing("t0", "Water boils at 100 C at sea level.");

let tile = |id: &str, content: &str| TileInput {
    id: id.into(),
    content: content.into(),
    confidence: 0.9,
    domain: "physics".into(),
    created_at: 1_000,
    refreshed_at: 0,
    usage_count: 0,
    success_rate: 0.0,
    tags: vec![],
};

// Identical words: Jaccard 1.0, similarity gate fails.
let dup = validator.validate_at(&tile("t1", "Water boils at 100 C at sea level."), 2_000);
assert!(!dup.accepted);
assert_eq!(dup.get_check("similarity").map(|c| c.passed), Some(false));

// Different words, fresh, confident: accepted.
let fresh = validator.validate_at(&tile("t2", "Ice melts at zero degrees Celsius."), 2_000);
assert!(fresh.accepted, "{:?}", fresh.checks);
```

## API guide

| Item | Signature | Failure mode |
|---|---|---|
| `TileValidator::with_defaults()` / `::new(config)` | construction | config unvalidated; nonsensical thresholds give nonsensical verdicts |
| `register_existing(id, content)` | add to similarity corpus | duplicates allowed; corpus only grows |
| `validate(&tile) -> ValidationResult` | system-clock form | clock before epoch reads as 0 |
| `validate_at(&tile, now) -> ValidationResult` | deterministic form | future timestamps fail freshness |
| `ValidationResult::{pass_count, fail_count, get_check(name)}` | readings | `get_check` returns `None` for unknown names |
| `ValidationConfig` fields | all public, see Theory for defaults | — |

Cost: similarity is O(corpus × words) per validation with fresh
lowercasing and set construction each call. No panics on caller input;
no error type — rejection is data (`accepted: false` plus reasons).

## Honest limitations

- Word-set Jaccard only: word order, negation, and meaning are invisible.
  "Water boils at 100 C" and "Water never boils at 100 C" are 0.83
  similar and the second passes as non-duplicate.
- The corpus is whatever the caller registered; the validator cannot
  know about tiles it was not told about, and registration is
  append-only.
- Confidence and success rate are taken on trust; nothing calibrates
  them.
- Freshness trusts caller timestamps completely.

## Not this? Look next

- Need lifecycle stages (score/dedup/store/version) on one type? Use
  [plato-tile-core](https://github.com/SuperInstance/plato-tile-core).
- Need to *find* tiles by query rather than gate them? Use
  [plato-tile-search](https://github.com/SuperInstance/plato-tile-search).
- Need arbitrary structured constraints with dependencies? Use
  [plato-constraints](https://github.com/SuperInstance/plato-constraints).

## Goes with

Recipe: register the existing corpus (`register_existing` per stored
tile) → `validate_at` each submission → accepted tiles go to storage
(e.g. [plato-tile-core](https://github.com/SuperInstance/plato-tile-core)
`Store`) and indexing
([plato-tile-search](https://github.com/SuperInstance/plato-tile-search)
`index`); rejected tiles return their `checks` reasons to the submitter.
Handoff types: `TileInput` in, `ValidationResult` out.

## Help improve / expand

- Cache word sets at registration instead of rebuilding per validation;
  done when a corpus test shows identical verdicts and the similarity
  gate no longer allocates per tile.
- A `similarity` score that is not $1 - \max$ Jaccard must be a new
  config option, not a silent change.
- A tile accepted while duplicating a registered tile's exact words
  falsifies the similarity gate — submit both contents.

## References

- Jaccard, P. (1912). The distribution of the flora in the alpine zone.
  *New Phytologist* 11(2), 37–50.
- Broder, A. Z. (1997). On the resemblance and containment of documents.
  *Proc. Compression and Complexity of Sequences*, 21–29. (Shingling —
  the standard upgrade path when word sets are too coarse.)

MIT. Zero dependencies.
