//! Conformance for the explicit historical adapter.
//!
//! Vectors cover the layouts in the migration matrix: canonical data adapts
//! identically, Audit Trail swaps tenant/region back only when the result
//! is deterministic, and ambiguous conversions are rejected with the
//! original string preserved.

use hodei_hrn::{
    AdaptationError, CONTRACT_VERSION, HistoricalHrn, Hrn, MigrationClass, Origin, classify,
};

fn historical(origin: Origin, original: &str) -> HistoricalHrn {
    HistoricalHrn::new(origin, original)
}

#[test]
fn contract_version_matches_the_conformance_vectors() {
    let doc: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/vectors.json")).unwrap();
    assert_eq!(CONTRACT_VERSION, doc["contract"].as_str().unwrap());
    assert_eq!(CONTRACT_VERSION, "hrn:v2");
}

#[test]
fn artifacts_v2_adapts_identically_and_preserves_the_original() {
    let raw = "hrn:hodei:artifacts:eu-west-1:acme:repository/releases";
    let adapted = historical(Origin::ArtifactsV2, raw).adapt().unwrap();
    assert_eq!(adapted.original(), raw);
    assert_eq!(adapted.origin(), Origin::ArtifactsV2);
    assert_eq!(adapted.canonical().to_string(), raw);
    assert!(!adapted.rewrote_original());
}

#[test]
fn artifacts_v1_empty_region_is_the_alias_form() {
    let raw = "hrn:aws:iam::123456789012:User/alice";
    let adapted = historical(Origin::ArtifactsV1, raw).adapt().unwrap();
    assert_eq!(adapted.original(), raw);
    assert_eq!(adapted.canonical().to_string(), raw);
    assert_eq!(adapted.canonical().region(), "");
}

#[test]
fn artifacts_v1_with_a_region_is_rejected_as_ambiguous() {
    let raw = "hrn:hodei:artifacts:eu:acme:repository/r";
    let preserved = historical(Origin::ArtifactsV1, raw);
    assert_eq!(
        preserved.adapt().unwrap_err(),
        AdaptationError::AmbiguousOrigin
    );
    // A failed adaptation must not lose the evidence needed to decide later.
    assert_eq!(preserved.original(), raw);
    assert_eq!(preserved.origin(), Origin::ArtifactsV1);
}

#[test]
fn audit_trail_swaps_tenant_and_region_back_and_preserves_the_original() {
    // Audit Trail layout: partition:service:tenant:region:type/path.
    let raw = "hrn:hodei:audit:tenant-a:eu-west-1:event/1";
    let adapted = historical(Origin::AuditTrail, raw).adapt().unwrap();

    assert_eq!(adapted.original(), raw, "the persisted string is evidence");
    assert_eq!(adapted.origin(), Origin::AuditTrail);
    assert!(adapted.rewrote_original());
    let canonical: &Hrn = adapted.canonical();
    assert_eq!(canonical.region(), "eu-west-1");
    assert_eq!(canonical.account(), "tenant-a");
    assert_eq!(
        canonical.to_string(),
        "hrn:hodei:audit:eu-west-1:tenant-a:event/1"
    );

    // The conservative gate still refuses to interpret the raw string as
    // canonical: adaptation is the explicit, auditable step.
    assert!(matches!(
        classify(Origin::AuditTrail, raw),
        Err(hodei_hrn::HrnError::AmbiguousOrigin)
    ));
}

#[test]
fn audit_trail_global_region_is_an_ambiguous_conversion() {
    // Audit Trail serializes an absent region as "global". Converting it to
    // the literal canonical region "global" (or to "") is a service
    // decision, so the adapter rejects it and keeps the original.
    let raw = "hrn:hodei:audit:tenant-a:global:event/1";
    let preserved = historical(Origin::AuditTrail, raw);
    match preserved.adapt().unwrap_err() {
        AdaptationError::AmbiguousConversion { reason } => {
            assert!(reason.contains("global"), "reason must name the ambiguity");
        }
        other => panic!("expected AmbiguousConversion, got {other:?}"),
    }
    assert_eq!(preserved.original(), raw);
}

#[test]
fn audit_trail_swap_that_does_not_validate_is_rejected_not_coerced() {
    // "EU-WEST-1" is a valid account-position value but an invalid canonical
    // region (lowercase only). Swap-and-hope would corrupt the identity.
    let raw = "hrn:hodei:audit:tenant-a:EU-WEST-1:event/1";
    let preserved = historical(Origin::AuditTrail, raw);
    assert!(
        matches!(preserved.adapt(), Err(AdaptationError::Invalid(_))),
        "an invalid swapped layout must be rejected"
    );
    assert_eq!(preserved.original(), raw);
}

#[test]
fn authz_v1_and_unknown_origins_are_rejected_without_provenance() {
    for origin in [Origin::HodeiAuthzV1, Origin::Unknown] {
        let raw = "hrn:hodei:authz:eu-west-1:tenant-a:policy/p1";
        let preserved = historical(origin, raw);
        assert_eq!(
            preserved.adapt().unwrap_err(),
            AdaptationError::AmbiguousOrigin,
            "origin {origin:?} must not imply tenant == account"
        );
        assert_eq!(preserved.original(), raw);
    }
}

#[test]
fn syntactically_invalid_strings_are_rejected_under_every_origin() {
    for origin in [
        Origin::ArtifactsV2,
        Origin::ArtifactsV1,
        Origin::AuditTrail,
        Origin::HodeiAuthzV1,
        Origin::Unknown,
    ] {
        let raw = "hrn:hodei:artifacts:eu:acme:Action/read";
        let preserved = historical(origin, raw);
        assert!(
            matches!(preserved.adapt(), Err(AdaptationError::Invalid(_))),
            "origin {origin:?} must not turn an action into a resource"
        );
        assert_eq!(preserved.original(), raw);
    }
}

#[test]
fn canonicalization_is_reported_and_the_original_survives() {
    let raw = "hrn:hodei:Artifacts:eu-west-1:acme:repository/releases";
    let adapted = historical(Origin::ArtifactsV2, raw).adapt().unwrap();
    assert_eq!(adapted.original(), raw);
    assert_eq!(
        adapted.canonical().to_string(),
        "hrn:hodei:artifacts:eu-west-1:acme:repository/releases"
    );
    assert!(adapted.rewrote_original());

    let (_, class) = classify(Origin::ArtifactsV2, raw).unwrap();
    assert_eq!(class, MigrationClass::Alias);
}
