//! Shared contract collection and registry integrity (HSP-569).
//!
//! The canonical documents live in `contracts/shared/`; the copies
//! under `tests/fixtures/shared/` are synced by
//! `scripts/sync-shared-contracts.sh` and checked by
//! `scripts/check-shared-contracts.sh`. Declaring a contract or a
//! case is never execution: `transport-declared` cases are validated
//! for shape only and must stay unexecuted until their unlock holds.

use std::collections::BTreeSet;

use hodei_hrn::{Hrn, HrnError, Origin, classify};
use serde_json::Value;

const CASES: &str = include_str!("fixtures/shared/contract-cases.json");
const REGISTRY: &str = include_str!("fixtures/shared/registry.json");
const PROFILES: [&str; 4] = ["core", "embedded", "grpc", "web-oidc"];
const STATUSES: [&str; 4] = ["probado", "omitido", "fallido", "bloqueado"];

fn cases_doc() -> Value {
    serde_json::from_str(CASES).expect("contract-cases.json must be valid JSON")
}

fn registry_doc() -> Value {
    serde_json::from_str(REGISTRY).expect("registry.json must be valid JSON")
}

fn case_ids(doc: &Value) -> BTreeSet<String> {
    doc["cases"]
        .as_array()
        .expect("cases array")
        .iter()
        .map(|case| case["id"].as_str().expect("case id").to_string())
        .collect()
}

#[test]
fn collection_has_controlled_clock_and_finite_reproducible_cases() {
    let doc = cases_doc();
    assert_eq!(doc["schemaVersion"], 1);
    assert_eq!(doc["kind"], "hodei-shared-contract-cases");
    assert!(
        doc["source"]
            .as_str()
            .expect("source")
            .contains("contracts/shared/contract-cases.json"),
        "the canonical source must stay visible in every copy"
    );
    let now = doc["clock"]["fixedNowEpochSecs"]
        .as_i64()
        .expect("fixedNowEpochSecs must be an integer");
    assert!(now > 0, "the fixed clock must be a real instant");

    let profiles: Vec<&str> = doc["profiles"]
        .as_array()
        .expect("profiles array")
        .iter()
        .map(|profile| profile.as_str().expect("profile label"))
        .collect();
    assert_eq!(profiles, PROFILES.to_vec());

    let cases = doc["cases"].as_array().expect("cases array");
    assert!(cases.len() >= 30, "the collection must stay substantive");
    let mut ids = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for case in cases {
        let id = case["id"].as_str().expect("case id");
        assert!(ids.insert(id.to_string()), "duplicate case id: {id}");
        kinds.insert(case["kind"].as_str().expect("case kind"));
        for ctr in case["ctrs"].as_array().expect("ctrs array") {
            let label = ctr.as_str().expect("CTR label");
            let number: u32 = label
                .strip_prefix("CTR-")
                .unwrap_or_else(|| panic!("{id}: malformed CTR label {label}"))
                .parse()
                .unwrap_or_else(|_| panic!("{id}: malformed CTR label {label}"));
            assert!((1..=32).contains(&number), "{id}: CTR out of range {label}");
        }
        for profile in case["profiles"].as_array().expect("case profiles") {
            let label = profile.as_str().expect("case profile");
            assert!(PROFILES.contains(&label), "{id}: unknown profile {label}");
        }
        if case["kind"] == "transport-declared" {
            assert!(
                !case["declared"]
                    .as_str()
                    .expect("declared")
                    .trim()
                    .is_empty(),
                "{id}: declared cases must state what they declare"
            );
            assert!(
                !case["unlock"].as_str().expect("unlock").trim().is_empty(),
                "{id}: declared cases must state their unlock condition"
            );
        }
    }
    for expected in [
        "decision",
        "config",
        "freshness",
        "hrn",
        "transport-declared",
    ] {
        assert!(kinds.contains(expected), "missing case kind {expected}");
    }
}

#[test]
fn hrn_cases_execute_against_the_canonical_parser() {
    let doc = cases_doc();
    let mut executed = 0;
    for case in doc["cases"].as_array().expect("cases array") {
        if case["kind"] != "hrn" {
            continue;
        }
        executed += 1;
        let id = case["id"].as_str().expect("case id");
        let input = case["input"].as_str().expect("hrn input");
        let expected = &case["expected"];
        match expected["syntax"].as_str().expect("expected syntax") {
            "valid" => {
                let hrn = Hrn::parse(input)
                    .unwrap_or_else(|error| panic!("{id}: expected valid HRN, got {error}"));
                if let Some(canonical) = expected["canonical"].as_str() {
                    assert_eq!(hrn.to_string(), canonical, "{id}: canonical form");
                }
                if expected["migration"] == "ambiguous" {
                    let origin = Origin::from_label(case["origin"].as_str().expect("origin"))
                        .unwrap_or_else(|| panic!("{id}: unknown origin label"));
                    assert!(
                        matches!(classify(origin, input), Err(HrnError::AmbiguousOrigin)),
                        "{id}: an ambiguous layout must not convert without provenance"
                    );
                }
            }
            "invalid" => {
                assert!(
                    Hrn::parse(input).is_err(),
                    "{id}: expected invalid HRN {input:?}"
                );
            }
            other => panic!("{id}: unknown expected syntax {other}"),
        }
    }
    assert!(
        executed >= 3,
        "hrn cases must execute, not just be declared"
    );
}

#[test]
fn registry_maps_every_ctr_with_an_honest_initial_status() {
    let cases = cases_doc();
    let known_cases = case_ids(&cases);
    let executable: BTreeSet<String> = cases["cases"]
        .as_array()
        .expect("cases array")
        .iter()
        .filter(|case| case["kind"] != "transport-declared")
        .map(|case| case["id"].as_str().expect("case id").to_string())
        .collect();

    let registry = registry_doc();
    assert_eq!(registry["schemaVersion"], 1);
    assert_eq!(registry["kind"], "hodei-contract-registry");
    let contracts = registry["contracts"].as_array().expect("contracts array");
    assert_eq!(contracts.len(), 32, "CTR-01..32 must all be mapped");

    let mut referenced = BTreeSet::new();
    for (index, contract) in contracts.iter().enumerate() {
        let expected_id = format!("CTR-{:02}", index + 1);
        let id = contract["id"].as_str().expect("contract id");
        assert_eq!(id, expected_id, "contracts must be CTR-01..32 in order");
        let status = contract["initialStatus"].as_str().expect("initialStatus");
        assert!(STATUSES.contains(&status), "{id}: unknown status {status}");

        let case_refs: Vec<String> = contract["cases"]
            .as_array()
            .expect("cases array")
            .iter()
            .map(|case| case.as_str().expect("case ref").to_string())
            .collect();
        for case_ref in &case_refs {
            assert!(
                known_cases.contains(case_ref),
                "{id}: unknown case {case_ref}"
            );
            referenced.insert(case_ref.clone());
        }
        for profile in contract["profiles"].as_array().expect("profiles array") {
            let label = profile["profile"].as_str().expect("profile label");
            assert!(PROFILES.contains(&label), "{id}: unknown profile {label}");
            let profile_status = profile["status"].as_str().expect("profile status");
            assert!(
                STATUSES.contains(&profile_status),
                "{id}/{label}: unknown profile status {profile_status}"
            );
        }
        if status != "probado" {
            let unlock = contract["unlockCondition"]
                .as_str()
                .unwrap_or_default()
                .trim();
            assert!(
                !unlock.is_empty(),
                "{id}: a non-probado status must state its exact unlock condition"
            );
        } else {
            let has_executable_case = case_refs.iter().any(|case| executable.contains(case));
            let has_refs = !contract["evidence"]["refs"]
                .as_array()
                .expect("evidence refs")
                .is_empty();
            assert!(
                has_executable_case || has_refs,
                "{id}: probado requires executed cases or executed references"
            );
        }
    }
    let unreferenced: Vec<&String> = known_cases.difference(&referenced).collect();
    assert!(
        unreferenced.is_empty(),
        "every collection case must be mapped by the registry: {unreferenced:?}"
    );
}

#[test]
fn feature_combinations_are_declared_with_or_without_execution() {
    let registry = registry_doc();
    let combos = registry["featureCombos"]
        .as_array()
        .expect("featureCombos array");
    assert!(!combos.is_empty(), "feature combinations must be declared");
    for combo in combos {
        let crate_name = combo["crate"].as_str().expect("combo crate");
        let compiled = combo["compiledHere"].as_bool().expect("compiledHere flag");
        if compiled {
            assert!(
                !combo["command"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .is_empty(),
                "{crate_name}: a compiled-here combo must name its exact command"
            );
        } else {
            assert!(
                !combo["unlockCondition"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .is_empty(),
                "{crate_name}: a not-compiled combo must state its unlock condition"
            );
        }
    }
}
