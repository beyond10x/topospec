//! Tests of `topospec_adapters::clock`.

use topospec_adapters::clock::{now, rfc3339};

#[test]
fn seconds_since_the_epoch_print_as_utc() {
    assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(rfc3339(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(rfc3339(1_796_040_000), "2026-11-30T12:00:00Z");
    assert_eq!(rfc3339(1_796_040_000 + 86_399), "2026-12-01T11:59:59Z");
}

#[test]
fn now_is_after_the_recordings() {
    let now = now();
    assert_eq!(now.len(), "2026-11-30T12:00:00Z".len(), "{now}");
    assert!(now.as_str() > "2026-11-30T00:00:00Z", "{now}");
}
