//! Tests of `topospec_core::model`.

use std::collections::BTreeMap;

use serde::Deserialize;

const DUPLICATE: &str = "system: b10x:weft\nsystem: b10x:substrate\n";

#[test]
fn the_yaml_value_rejects_a_duplicate_mapping_key() {
    let parsed: Result<serde_yaml_ng::Value, _> = serde_yaml_ng::from_str(DUPLICATE);
    let error = parsed.expect_err("a duplicate key must not parse");
    assert!(
        error.to_string().contains("duplicate entry"),
        "the error does not name the duplicate key: {error}"
    );
}

#[test]
fn a_derived_struct_rejects_a_duplicate_field() {
    #[derive(Debug, Deserialize)]
    #[allow(dead_code)]
    struct Declaration {
        system: String,
    }
    let parsed: Result<Declaration, _> = serde_yaml_ng::from_str(DUPLICATE);
    let error = parsed.expect_err("a duplicate field must not parse");
    assert!(
        error.to_string().contains("duplicate field"),
        "the error does not name the duplicate field: {error}"
    );
}

/// A standard map keeps the last value without an error: a loader that reads a map must parse
/// through `serde_yaml_ng::Value` (or a derived struct) to see a duplicate key.
#[test]
fn a_standard_map_keeps_the_last_duplicate_without_an_error() {
    let parsed: BTreeMap<String, String> =
        serde_yaml_ng::from_str(DUPLICATE).expect("a standard map accepts a duplicate key");
    assert_eq!(parsed["system"], "b10x:substrate");
}
