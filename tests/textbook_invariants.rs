use plato_tile_validate::{TileInput, TileValidator};

fn tile(content: &str) -> TileInput {
    TileInput {
        id: "t".into(),
        content: content.into(),
        confidence: 0.9,
        domain: "physics".into(),
        created_at: 1_000,
        refreshed_at: 0,
        usage_count: 0,
        success_rate: 0.0,
        tags: vec![],
    }
}

#[test]
fn duplicate_words_rejected_fresh_accepted() {
    let mut v = TileValidator::with_defaults();
    v.register_existing("t0", "Water boils at 100 C at sea level.");
    assert!(
        !v.validate_at(&tile("Water boils at 100 C at sea level."), 2_000)
            .accepted
    );
    assert!(
        v.validate_at(&tile("Ice melts at zero degrees Celsius."), 2_000)
            .accepted
    );
}

#[test]
fn future_timestamp_and_low_confidence_fail() {
    let v = TileValidator::with_defaults();
    let r = v.validate_at(&tile("Some sufficiently long content here."), 500);
    assert!(!r.accepted);
    assert_eq!(r.get_check("freshness").map(|c| c.passed), Some(false));
    let mut low = tile("Some sufficiently long content here.");
    low.confidence = 0.1;
    assert!(!v.validate_at(&low, 2_000).accepted);
}
