//! Real JSON Schema validation of every canonical output plus negative tests
//! proving that malformed nested records are rejected.
use jsonschema::JSONSchema;
use std::fs;

fn load(schema_path: &str, data_path: &str) -> (JSONSchema, serde_json::Value) {
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(schema_path).unwrap()).unwrap();
    let data: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(data_path).unwrap()).unwrap();
    let compiled = JSONSchema::compile(&schema).expect("schema compiles");
    (compiled, data)
}

fn assert_valid(name: &str, schema_path: &str, data_path: &str) {
    let (compiled, data) = load(schema_path, data_path);
    let errors: Vec<String> = match compiled.validate(&data) {
        Ok(()) => return,
        Err(errs) => errs.map(|e| e.to_string()).collect(),
    };
    for e in &errors {
        eprintln!("{name} validation error: {e}");
    }
    panic!("{name} failed schema validation");
}

fn assert_invalid(name: &str, schema_path: &str, data: serde_json::Value) {
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(schema_path).unwrap()).unwrap();
    let compiled = JSONSchema::compile(&schema).expect("schema compiles");
    assert!(
        compiled.validate(&data).is_err(),
        "{name}: invalid data unexpectedly validated"
    );
}

#[test]
fn validate_inventory() {
    assert_valid(
        "inventory.json",
        "schemas/inventory.schema.json",
        "output/inventory.json",
    );
}

#[test]
fn validate_as3_dump() {
    assert_valid(
        "as3_dump.json",
        "schemas/class_dump.schema.json",
        "output/as3_dump.json",
    );
}

#[test]
fn validate_player_discovery() {
    assert_valid(
        "player_discovery.json",
        "schemas/discovery.schema.json",
        "output/player_discovery.json",
    );
}

#[test]
fn validate_reference_comparison() {
    assert_valid(
        "reference_comparison.json",
        "schemas/reference_comparison.schema.json",
        "output/reference_comparison.json",
    );
}

#[test]
fn validate_run_manifest() {
    assert_valid(
        "run_manifest.json",
        "schemas/run_manifest.schema.json",
        "output/run_manifest.json",
    );
}

#[test]
fn validate_abc_dump() {
    assert_valid(
        "abc_dump.json",
        "schemas/abc_dump.schema.json",
        "output/abc_dump.json",
    );
}

#[test]
fn validate_synthetic_as3_dump() {
    assert_valid(
        "synthetic_as3_dump.json",
        "schemas/class_dump.schema.json",
        "output/synthetic_as3_dump.json",
    );
}

#[test]
fn validate_static_verification() {
    assert_valid(
        "static_verification.json",
        "schemas/static_verification.schema.json",
        "output/static_verification.json",
    );
}

// ── Negative tests: strengthened schemas must reject malformed nested records ──

#[test]
fn negative_discovery_rejects_bad_confidence_enum() {
    let (_, mut data) = load(
        "schemas/discovery.schema.json",
        "output/player_discovery.json",
    );
    data["winner"]["confidence"] = serde_json::json!("bogus");
    assert_invalid(
        "discovery bad confidence",
        "schemas/discovery.schema.json",
        data,
    );
}

#[test]
fn negative_discovery_rejects_non_hex_semantic_offset() {
    let (_, mut data) = load(
        "schemas/discovery.schema.json",
        "output/player_discovery.json",
    );
    data["winner"]["semantic_fields"]["damage"]["offset"] = serde_json::json!("0xZZ");
    assert_invalid(
        "discovery bad offset",
        "schemas/discovery.schema.json",
        data,
    );
}

#[test]
fn negative_class_dump_rejects_slot_without_kind() {
    let (_, mut data) = load("schemas/class_dump.schema.json", "output/as3_dump.json");
    let slot = data["classes"]["Entity"]["slots"][0]
        .as_object_mut()
        .expect("slot object");
    slot.remove("kind");
    assert_invalid(
        "class dump missing slot kind",
        "schemas/class_dump.schema.json",
        data,
    );
}

#[test]
fn negative_class_dump_rejects_bad_instance_size_hex() {
    let (_, mut data) = load("schemas/class_dump.schema.json", "output/as3_dump.json");
    data["classes"]["Entity"]["instance_size"]["hex"] = serde_json::json!("638");
    assert_invalid("class dump bad hex", "schemas/class_dump.schema.json", data);
}

#[test]
fn negative_stable_reference_rejects_bad_result_enum() {
    let (_, mut data) = load(
        "schemas/reference_comparison.schema.json",
        "output/reference_comparison.json",
    );
    data["stable_reference"]["records"][0]["result"] = serde_json::json!("confirmed_match");
    assert_invalid(
        "stable ref bad result enum",
        "schemas/reference_comparison.schema.json",
        data,
    );
}

#[test]
fn negative_message_entry_rejects_bad_category() {
    let (_, mut data) = load(
        "schemas/reference_comparison.schema.json",
        "output/reference_comparison.json",
    );
    data["message_txt"]["entries"][0]["category"] = serde_json::json!("pointer_chain");
    assert_invalid(
        "message entry bad category",
        "schemas/reference_comparison.schema.json",
        data,
    );
}

#[test]
fn negative_historical_metric_rejects_bad_matches() {
    let (_, mut data) = load(
        "schemas/reference_comparison.schema.json",
        "output/reference_comparison.json",
    );
    let m = &mut data["player_layout"]["structural_matches"][0];
    m["memory_layout_shape"]["matched"] = serde_json::json!(-5);
    assert_invalid(
        "historical metric negative matched",
        "schemas/reference_comparison.schema.json",
        data,
    );
}

#[test]
fn negative_run_manifest_rejects_short_sha256() {
    let (_, mut data) = load(
        "schemas/run_manifest.schema.json",
        "output/run_manifest.json",
    );
    data["inputs"][0]["sha256"] = serde_json::json!("abc");
    assert_invalid(
        "run manifest bad sha256",
        "schemas/run_manifest.schema.json",
        data,
    );
}

#[test]
fn negative_inventory_rejects_drive_prefix_path() {
    let (_, mut data) = load("schemas/inventory.schema.json", "output/inventory.json");
    data["files"][0]["path"] = serde_json::json!("D:/projects/bh/gamefiles/Entity.as");
    assert_invalid(
        "inventory drive prefix",
        "schemas/inventory.schema.json",
        data,
    );
}

// ── Phase 2.2B negative tests ──

#[test]
fn negative_abc_dump_rejects_bad_tag_code_type() {
    let (_, mut data) = load("schemas/abc_dump.schema.json", "output/abc_dump.json");
    data["abc_blocks"][0]["tag_code"] = serde_json::json!("eighty-two");
    assert_invalid(
        "abc dump bad tag code type",
        "schemas/abc_dump.schema.json",
        data,
    );
}

#[test]
fn negative_abc_dump_rejects_missing_block_index() {
    let (_, mut data) = load("schemas/abc_dump.schema.json", "output/abc_dump.json");
    data["abc_blocks"][0]
        .as_object_mut()
        .expect("block object")
        .remove("block_index");
    assert_invalid(
        "abc dump missing block index",
        "schemas/abc_dump.schema.json",
        data,
    );
}

#[test]
fn negative_abc_dump_rejects_invalid_trait_kind() {
    let (_, mut data) = load("schemas/abc_dump.schema.json", "output/abc_dump.json");
    data["classes"][0]["fields"][0]["trait_kind"] = serde_json::json!("weird");
    assert_invalid(
        "abc dump invalid trait kind",
        "schemas/abc_dump.schema.json",
        data,
    );
}

#[test]
fn negative_abc_dump_rejects_negative_slot_id() {
    let (_, mut data) = load("schemas/abc_dump.schema.json", "output/abc_dump.json");
    data["classes"][0]["fields"][0]["abc_slot_id"] = serde_json::json!(-1);
    assert_invalid(
        "abc dump negative slot id",
        "schemas/abc_dump.schema.json",
        data,
    );
}

#[test]
fn negative_abc_dump_rejects_invalid_hex_byte_offset() {
    let (_, mut data) = load("schemas/abc_dump.schema.json", "output/abc_dump.json");
    data["classes"][0]["fields"][0]["byte_offset_hex"] = serde_json::json!("32");
    assert_invalid("abc dump invalid hex", "schemas/abc_dump.schema.json", data);
}

#[test]
fn negative_abc_dump_rejects_missing_qname() {
    let (_, mut data) = load("schemas/abc_dump.schema.json", "output/abc_dump.json");
    data["classes"][0]
        .as_object_mut()
        .expect("class object")
        .remove("qname");
    assert_invalid(
        "abc dump missing qname",
        "schemas/abc_dump.schema.json",
        data,
    );
}

#[test]
fn negative_abc_dump_rejects_placeholder_field_structure() {
    // A placeholder field omits the distinct abc_slot_id/pool_index/offset
    // indices; removing abc_slot_id must be rejected.
    let (_, mut data) = load("schemas/abc_dump.schema.json", "output/abc_dump.json");
    data["classes"][0]["fields"][0]
        .as_object_mut()
        .expect("field object")
        .remove("abc_slot_id");
    assert_invalid(
        "abc dump placeholder field",
        "schemas/abc_dump.schema.json",
        data,
    );
}

#[test]
fn negative_static_verification_rejects_invalid_status() {
    let (_, mut data) = load(
        "schemas/static_verification.schema.json",
        "output/static_verification.json",
    );
    data["class_results"][0]["status"] = serde_json::json!("bogus");
    assert_invalid(
        "verification invalid status",
        "schemas/static_verification.schema.json",
        data,
    );
}

#[test]
fn negative_static_verification_rejects_malformed_field_diff() {
    let (_, mut data) = load(
        "schemas/static_verification.schema.json",
        "output/static_verification.json",
    );
    // field diff without the required "kind"
    data["class_results"][0]["field_diffs"] = serde_json::json!([
        { "field": "damage", "as3_value": "Number", "abc_value": "int" }
    ]);
    assert_invalid(
        "verification malformed field diff",
        "schemas/static_verification.schema.json",
        data,
    );
}

#[test]
fn negative_class_dump_rejects_non_array_interfaces() {
    let (_, mut data) = load(
        "schemas/class_dump.schema.json",
        "output/synthetic_as3_dump.json",
    );
    data["classes"]["SyntheticEntity"]["interfaces"] = serde_json::json!("IDamageable");
    assert_invalid(
        "class dump bad interfaces",
        "schemas/class_dump.schema.json",
        data,
    );
}

#[test]
fn negative_static_verification_rejects_negative_class_count() {
    let (_, mut data) = load(
        "schemas/static_verification.schema.json",
        "output/static_verification.json",
    );
    data["summary"]["total_classes"] = serde_json::json!(-1);
    assert_invalid(
        "verification negative count",
        "schemas/static_verification.schema.json",
        data,
    );
}

// ── Phase 3A design-artifact validation ──

#[test]
fn validate_runtime_anchor_catalog() {
    assert_valid(
        "runtime_anchor_catalog.json",
        "schemas/runtime_anchor_catalog.schema.json",
        "output/runtime_anchor_catalog.json",
    );
}

#[test]
fn validate_phase3b_cli_contract() {
    assert_valid(
        "phase3b_cli_contract.json",
        "schemas/phase3b_cli_contract.schema.json",
        "output/phase3b_cli_contract.json",
    );
}

#[test]
fn validate_runtime_fingerprint_example() {
    assert_valid(
        "runtime_fingerprint.example.json",
        "schemas/runtime_fingerprint.schema.json",
        "output/examples/runtime_fingerprint.example.json",
    );
}

#[test]
fn validate_runtime_candidate_example() {
    assert_valid(
        "runtime_candidate.example.json",
        "schemas/runtime_candidate.schema.json",
        "output/examples/runtime_candidate.example.json",
    );
}

#[test]
fn validate_runtime_validation_example() {
    assert_valid(
        "runtime_validation.example.json",
        "schemas/runtime_validation.schema.json",
        "output/examples/runtime_validation.example.json",
    );
}

#[test]
fn validate_readonly_snapshot_example() {
    assert_valid(
        "readonly_snapshot.example.json",
        "schemas/readonly_snapshot.schema.json",
        "output/examples/readonly_snapshot.example.json",
    );
}

#[test]
fn validate_design_check() {
    assert_valid(
        "phase3a_design_check.json",
        "schemas/design_check.schema.json",
        "output/phase3a_design_check.json",
    );
}

#[test]
fn negative_anchor_catalog_rejects_bad_status() {
    let (_, mut data) = load(
        "schemas/runtime_anchor_catalog.schema.json",
        "output/runtime_anchor_catalog.json",
    );
    data["anchors"][0]["status"] = serde_json::json!("rock_solid");
    assert_invalid(
        "anchor catalog bad status",
        "schemas/runtime_anchor_catalog.schema.json",
        data,
    );
}

#[test]
fn negative_anchor_catalog_rejects_bad_category() {
    let (_, mut data) = load(
        "schemas/runtime_anchor_catalog.schema.json",
        "output/runtime_anchor_catalog.json",
    );
    data["anchors"][0]["category"] = serde_json::json!("pointer_magic");
    assert_invalid(
        "anchor catalog bad category",
        "schemas/runtime_anchor_catalog.schema.json",
        data,
    );
}

#[test]
fn negative_anchor_catalog_rejects_non_hex_value() {
    let (_, mut data) = load(
        "schemas/runtime_anchor_catalog.schema.json",
        "output/runtime_anchor_catalog.json",
    );
    data["anchors"][0]["hex"] = serde_json::json!("5D8");
    assert_invalid(
        "anchor catalog non-hex",
        "schemas/runtime_anchor_catalog.schema.json",
        data,
    );
}

#[test]
fn negative_cli_contract_rejects_missing_validation_gates() {
    let (_, mut data) = load(
        "schemas/phase3b_cli_contract.schema.json",
        "output/phase3b_cli_contract.json",
    );
    data["commands"][0]
        .as_object_mut()
        .expect("command object")
        .remove("validation_gates");
    assert_invalid(
        "cli contract missing gates",
        "schemas/phase3b_cli_contract.schema.json",
        data,
    );
}

#[test]
fn negative_fingerprint_rejects_bad_profile_status() {
    let (_, mut data) = load(
        "schemas/runtime_fingerprint.schema.json",
        "output/examples/runtime_fingerprint.example.json",
    );
    data["anchor_profile_status"] = serde_json::json!("trusted_forever");
    assert_invalid(
        "fingerprint bad profile status",
        "schemas/runtime_fingerprint.schema.json",
        data,
    );
}

#[test]
fn negative_candidate_rejects_bad_check_result() {
    let (_, mut data) = load(
        "schemas/runtime_candidate.schema.json",
        "output/examples/runtime_candidate.example.json",
    );
    data["checks"][0]["result"] = serde_json::json!("maybe");
    assert_invalid(
        "candidate bad check result",
        "schemas/runtime_candidate.schema.json",
        data,
    );
}

#[test]
fn negative_design_check_rejects_bad_confidence() {
    let (_, mut data) = load(
        "schemas/design_check.schema.json",
        "output/phase3a_design_check.json",
    );
    data["entity_validation"][0]["confidence"] = serde_json::json!("very");
    assert_invalid(
        "design check bad confidence",
        "schemas/design_check.schema.json",
        data,
    );
}

#[test]
fn validate_live_fingerprint_example() {
    assert_valid(
        "runtime_fingerprint.live.example.json",
        "schemas/runtime_fingerprint.schema.json",
        "output/examples/runtime_fingerprint.live.example.json",
    );
}

#[test]
fn validate_live_modules_example() {
    assert_valid(
        "live_modules.example.json",
        "schemas/live_modules.schema.json",
        "output/examples/live_modules.example.json",
    );
}

#[test]
fn validate_anchor_validation_example() {
    assert_valid(
        "anchor_validation.example.json",
        "schemas/anchor_validation.schema.json",
        "output/examples/anchor_validation.example.json",
    );
}

#[test]
fn validate_phase3b_manifest_example() {
    assert_valid(
        "phase3b_run_manifest.example.json",
        "schemas/phase3b_run_manifest.schema.json",
        "output/examples/phase3b_run_manifest.example.json",
    );
}

#[test]
fn negative_live_modules_rejects_numeric_base() {
    let (_, mut data) = load(
        "schemas/live_modules.schema.json",
        "output/examples/live_modules.example.json",
    );
    data["modules"][0]["base"] = serde_json::json!(123456);
    assert_invalid(
        "live_modules numeric base",
        "schemas/live_modules.schema.json",
        data,
    );
}

#[test]
fn negative_anchor_validation_rejects_numeric_pointer() {
    let (_, mut data) = load(
        "schemas/anchor_validation.schema.json",
        "output/examples/anchor_validation.example.json",
    );
    data["samples"][0]["p"] = serde_json::json!(7_940_000_010_000i64);
    assert_invalid(
        "anchor_validation numeric pointer",
        "schemas/anchor_validation.schema.json",
        data,
    );
}

#[test]
fn negative_anchor_validation_rejects_bad_route_status() {
    let (_, mut data) = load(
        "schemas/anchor_validation.schema.json",
        "output/examples/anchor_validation.example.json",
    );
    data["routes"][0]["status"] = serde_json::json!("maybe");
    assert_invalid(
        "anchor_validation bad route status",
        "schemas/anchor_validation.schema.json",
        data,
    );
}

#[test]
fn negative_phase3b_manifest_rejects_string_exit_code() {
    let (_, mut data) = load(
        "schemas/phase3b_run_manifest.schema.json",
        "output/examples/phase3b_run_manifest.example.json",
    );
    data["commands"][0]["exit_code"] = serde_json::json!("zero");
    assert_invalid(
        "phase3b manifest string exit code",
        "schemas/phase3b_run_manifest.schema.json",
        data,
    );
}

#[test]
fn validate_phase3b_live_run_manifest() {
    assert_valid(
        "phase3b_run_manifest.json (live)",
        "schemas/phase3b_run_manifest.schema.json",
        "output/live/phase3b_run_manifest.json",
    );
}

#[test]
fn negative_phase3b_live_manifest_rejects_string_exit_code() {
    let (_, mut data) = load(
        "schemas/phase3b_run_manifest.schema.json",
        "output/live/phase3b_run_manifest.json",
    );
    data["commands"][0]["exit_code"] = serde_json::json!("zero");
    assert_invalid(
        "phase3b live manifest string exit code",
        "schemas/phase3b_run_manifest.schema.json",
        data,
    );
}

#[test]
fn validate_live_anchor_profile_assessment() {
    // The live anchor_validation.json embeds the anchor-profile model; the
    // runtime_anchor_profile schema must accept exactly that sub-object.
    let (_, data) = load(
        "schemas/runtime_anchor_profile.schema.json",
        "output/live/anchor_validation.json",
    );
    let profile = &data["profile_assessment"];
    let schema: serde_json::Value = serde_json::from_str(
        &fs::read_to_string("schemas/runtime_anchor_profile.schema.json").unwrap(),
    )
    .unwrap();
    let compiled = JSONSchema::compile(&schema).expect("schema compiles");
    let errors: Vec<String> = match compiled.validate(profile) {
        Ok(()) => return,
        Err(errs) => errs.map(|e| e.to_string()).collect(),
    };
    for e in &errors {
        eprintln!("runtime_anchor_profile validation error: {e}");
    }
    panic!("live profile_assessment failed runtime_anchor_profile schema validation");
}

#[test]
fn negative_live_anchor_profile_rejects_bad_status() {
    let (_, mut data) = load(
        "schemas/runtime_anchor_profile.schema.json",
        "output/live/anchor_validation.json",
    );
    data["profile_assessment"]["status"] = serde_json::json!("trusted_forever");
    let schema: serde_json::Value = serde_json::from_str(
        &fs::read_to_string("schemas/runtime_anchor_profile.schema.json").unwrap(),
    )
    .unwrap();
    let compiled = JSONSchema::compile(&schema).expect("schema compiles");
    assert!(
        compiled.validate(&data["profile_assessment"]).is_err(),
        "runtime_anchor_profile accepted an invalid status"
    );
}

// ── Phase 3C schemas ─────────────────────────────────────────────────────────

fn assert_valid_data(name: &str, schema_path: &str, data: serde_json::Value) {
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(schema_path).unwrap()).unwrap();
    let compiled = JSONSchema::compile(&schema).expect("schema compiles");
    let errors: Vec<String> = match compiled.validate(&data) {
        Ok(()) => return,
        Err(errs) => errs.map(|e| e.to_string()).collect(),
    };
    for e in &errors {
        eprintln!("{name} validation error: {e}");
    }
    panic!("{name} failed schema validation");
}

fn check(name: &str, passed: bool, detail: &str) -> serde_json::Value {
    serde_json::json!({ "name": name, "passed": passed, "detail": detail })
}

#[test]
fn validate_runtime_structure_anchor_subset() {
    assert_valid(
        "runtime_structure_anchor_subset.json",
        "schemas/runtime_structure_anchor_subset.schema.json",
        "output/runtime_structure_anchor_subset.json",
    );
}

#[test]
fn validate_runtime_structure_budget() {
    assert_valid(
        "runtime_structure_budget.json",
        "schemas/runtime_structure_budget.schema.json",
        "output/runtime_structure_budget.json",
    );
}

#[test]
fn negative_anchor_subset_rejects_unqualified_duplicate_style_record() {
    let (_, mut data) = load(
        "schemas/runtime_structure_anchor_subset.schema.json",
        "output/runtime_structure_anchor_subset.json",
    );
    data["anchors"][0]["category"] = serde_json::json!("guessed");
    assert_invalid(
        "anchor subset bad category",
        "schemas/runtime_structure_anchor_subset.schema.json",
        data,
    );
}

#[test]
fn negative_budget_rejects_unknown_sufficiency_status() {
    let (_, mut data) = load(
        "schemas/runtime_structure_budget.schema.json",
        "output/runtime_structure_budget.json",
    );
    data["structures"][0]["status"] = serde_json::json!("magically_enough");
    assert_invalid(
        "budget bad status",
        "schemas/runtime_structure_budget.schema.json",
        data,
    );
}

#[test]
fn validate_runtime_repin_profile_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4",
        "process_epoch": { "pid": 17208, "start_time": "2026-08-07T01:06:49Z" },
        "repins": [{
            "structure": "playertoplevel",
            "semantic_role": "avmcore_backref",
            "historical_offset": "0x20",
            "observed_offsets": ["0x120"],
            "stable_offsets": ["0x120"],
            "selected_offset": "0x120",
            "status": "strong_candidate",
            "samples": 5,
            "samples_with_matches": 5,
            "checks": [check("matches_every_sample", true, "1 stable offset(s) across 5 sample(s)")],
            "notes": ["build-scoped to the exact AIR SHA-256"]
        }],
        "warnings": []
    });
    assert_valid_data(
        "runtime repin profile positive",
        "schemas/runtime_repin_profile.schema.json",
        data,
    );
}

#[test]
fn negative_repin_profile_rejects_guessed_status() {
    let mut doc = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4",
        "process_epoch": { "pid": 1, "start_time": "x" },
        "repins": [{
            "structure": "playertoplevel", "semantic_role": "avmcore_backref",
            "historical_offset": "0x20", "observed_offsets": [], "stable_offsets": [],
            "selected_offset": null, "status": "guessed", "samples": 1,
            "samples_with_matches": 0, "checks": [], "notes": []
        }],
        "warnings": []
    });
    doc["repins"][0]["status"] = serde_json::json!("guessed");
    assert_invalid(
        "repin guessed status",
        "schemas/runtime_repin_profile.schema.json",
        doc,
    );
}

#[test]
fn validate_metadata_discovery_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4",
        "process_epoch": { "pid": 17208, "start_time": "2026-08-07T01:06:49Z" },
        "roots": [
            { "name": "P", "address": "0x00007FFD3AF70000" },
            { "name": "T", "address": "0x00007FFD3AF70000" },
            { "name": "C", "address": "0x00007FFD3AF70000" },
            { "name": "S", "address": "0x00007FFD3AF70000" }
        ],
        "pool": {
            "pool_candidate_q": "0x0", "pool_candidate_q2": "0x0",
            "routes_agree": false, "pool_validated": false,
            "named_traits": null,
            "checks": [check("pool_routes_agree", false, "disagree")]
        },
        "discovery": [
            { "name": "abcenv", "status": "unresolved", "address": null,
              "detail": "P+0xAD8 null", "checks": [check("abc_env_slot_readable", false, "0x0")] },
            { "name": "domain", "status": "unresolved", "address": null,
              "detail": "unreachable", "checks": [] },
            { "name": "namespace_set", "status": "unresolved", "address": null,
              "detail": "pool not validated", "checks": [] },
            { "name": "codecontext", "status": "validated", "address": "0x00007FFD3AF70000",
              "detail": "route C", "checks": [check("route_c_validated", true, "0x0")] }
        ],
        "class_walk_gate": {
            "pool_validated": false, "named_traits_validated": false,
            "string_layout_pinned": true, "traits_qname_anchor_usable": true
        },
        "warnings": []
    });
    assert_valid_data(
        "metadata discovery positive",
        "schemas/runtime_metadata_discovery.schema.json",
        data,
    );
}

#[test]
fn negative_metadata_discovery_rejects_unknown_step_status() {
    let mut doc = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4",
        "process_epoch": { "pid": 1, "start_time": "x" },
        "roots": [{ "name": "P", "address": "0x00007FFD3AF70000" }],
        "pool": {
            "pool_candidate_q": "0x0", "pool_candidate_q2": "0x0",
            "routes_agree": false, "pool_validated": false, "named_traits": null, "checks": []
        },
        "discovery": [{ "name": "abcenv", "status": "found_by_guess", "address": null,
                         "detail": "", "checks": [] }],
        "class_walk_gate": {
            "pool_validated": false, "named_traits_validated": false,
            "string_layout_pinned": false, "traits_qname_anchor_usable": false
        },
        "warnings": []
    });
    doc["discovery"][0]["status"] = serde_json::json!("found_by_guess");
    assert_invalid(
        "metadata discovery bogus status",
        "schemas/runtime_metadata_discovery.schema.json",
        doc,
    );
}

#[test]
fn validate_class_catalog_positive() {
    let data = serde_json::json!({
        "gated": false,
        "gate_reason": "",
        "gates": [
            check("pool_validated", true, "ok"),
            check("named_traits_hashtable_validated", true, "ok"),
            check("string_layout_pinned", true, "ok"),
            check("traits_qname_anchor", true, "ok")
        ],
        "table_address": "0x700000004000",
        "quads_scanned": 4,
        "occupied": 3,
        "empty": 1,
        "invalid": 0,
        "quad_audit": [],
        "class_count": 3,
        "classes": [
            {
                "qname": { "local_name": "Object", "namespace": "", "qualified": "Object" },
                "traits_address": "0x700000006000",
                "class_closure_address": null,
                "vtable_address": null,
                "base_traits_address": null,
                "kind": 3, "slot_count": 8, "status": "validated",
                "checks": [check("name_resolved", true, "Object")]
            },
            {
                "qname": { "local_name": "Entity", "namespace": "", "qualified": "Entity" },
                "traits_address": "0x700000007000",
                "class_closure_address": null,
                "vtable_address": null,
                "base_traits_address": null,
                "kind": 3, "slot_count": 282, "status": "validated",
                "checks": [check("name_resolved", true, "Entity")]
            },
            {
                "qname": { "local_name": "GameType", "namespace": "", "qualified": "GameType" },
                "traits_address": "0x700000008000",
                "class_closure_address": null,
                "vtable_address": null,
                "base_traits_address": null,
                "kind": 3, "slot_count": 8, "status": "validated",
                "checks": [check("name_resolved", true, "GameType")]
            }
        ],
        "wanted": [
            { "name": "Object", "resolved": true, "traits_address": "0x700000006000" },
            { "name": "Entity", "resolved": true, "traits_address": "0x700000007000" },
            { "name": "GameType", "resolved": true, "traits_address": "0x700000008000" },
            { "name": "CameraController", "resolved": false, "traits_address": null }
        ]
    });
    assert_valid_data(
        "class catalog positive",
        "schemas/runtime_class_catalog.schema.json",
        data,
    );
}

#[test]
fn negative_class_catalog_rejects_unvalidated_status() {
    let mut doc = serde_json::json!({
        "gated": true, "gate_reason": "string layout not pinned", "gates": [],
        "table_address": "0x700000004000", "quads_scanned": 0, "occupied": 0, "empty": 0, "invalid": 0, "quad_audit": [], "class_count": 0, "classes": [],
        "wanted": [{ "name": "Entity", "resolved": false, "traits_address": null }]
    });
    doc["wanted"][0]["resolved"] = serde_json::json!("maybe");
    assert_invalid(
        "class catalog non-bool resolved",
        "schemas/runtime_class_catalog.schema.json",
        doc,
    );
}

#[test]
fn validate_static_comparison_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "runtime_class_count": 2,
        "static_class_count": 10,
        "matched_qnames": 2,
        "comparisons": [
            { "qname": "Entity", "runtime_resolved": true, "static_present": true,
              "status": "qname_match" },
            { "qname": "GameType", "runtime_resolved": true, "static_present": true,
              "status": "qname_match" }
        ],
        "note": "metadata-to-metadata comparison only"
    });
    assert_valid_data(
        "static comparison positive",
        "schemas/runtime_static_class_comparison.schema.json",
        data,
    );
}

#[test]
fn negative_static_comparison_rejects_bogus_status() {
    let mut doc = serde_json::json!({
        "schema_version": "1", "runtime_class_count": 1, "static_class_count": 1,
        "matched_qnames": 0,
        "comparisons": [{ "qname": "X", "runtime_resolved": true, "static_present": false,
                           "status": "qname_match" }],
        "note": ""
    });
    doc["comparisons"][0]["status"] = serde_json::json!("trust_me");
    assert_invalid(
        "static comparison bogus status",
        "schemas/runtime_static_class_comparison.schema.json",
        doc,
    );
}

#[test]
fn validate_phase3c_run_manifest_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "tool_version": "0.1.0",
        "git_commit": "0123456789abcdef0123456789abcdef01234567",
        "live_source_commit": "0123456789abcdef0123456789abcdef01234567",
        "created_at_utc": "2026-08-07T00:00:00Z",
        "selected_pid": 17208,
        "process_start_time": "2026-08-07T01:06:49Z",
        "working_tree_clean_before_live": true,
        "inputs": [
            { "logical_name": "runtime_fingerprint", "path": "output/live/runtime_fingerprint.json",
              "sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3" }
        ],
        "outputs": [
            { "path": "output/live/runtime_repin_profile.json",
              "sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3" }
        ],
        "commands": [{
            "command": "cargo run -- live repin-runtime ...",
            "exit_code": 0,
            "started_at_utc": "2026-08-07T00:00:00Z",
            "finished_at_utc": "2026-08-07T00:00:01Z",
            "stdout": "", "stderr": "",
            "bytes_read": 1024, "budget_bytes": 8388608
        }],
        "read_budgets": { "repin": 8388608 },
        "warnings": []
    });
    assert_valid_data(
        "phase3c manifest positive",
        "schemas/phase3c_run_manifest.schema.json",
        data,
    );
}

// File-based validation of the actual Phase 3C live outputs.

#[test]
fn validate_live_phase3c_repin_profile() {
    assert_valid(
        "live runtime_repin_profile.json",
        "schemas/runtime_repin_profile.schema.json",
        "output/live/runtime_repin_profile.json",
    );
}

#[test]
fn validate_live_phase3c_metadata_discovery() {
    assert_valid(
        "live runtime_metadata_discovery.json",
        "schemas/runtime_metadata_discovery.schema.json",
        "output/live/runtime_metadata_discovery.json",
    );
}

#[test]
fn validate_live_phase3c_class_catalog() {
    assert_valid(
        "live runtime_class_catalog.json",
        "schemas/runtime_class_catalog.schema.json",
        "output/live/runtime_class_catalog.json",
    );
}

#[test]
fn validate_live_phase3c_run_manifest() {
    assert_valid(
        "live phase3c_run_manifest.json",
        "schemas/phase3c_run_manifest.schema.json",
        "output/live/phase3c_run_manifest.json",
    );
}

#[test]
fn negative_phase3c_manifest_rejects_string_clean_flag() {
    let mut doc = serde_json::json!({
        "schema_version": "1", "tool_version": "0.1.0",
        "live_source_commit": "0123456789abcdef0123456789abcdef01234567",
        "created_at_utc": "x", "selected_pid": 1, "process_start_time": "x",
        "working_tree_clean_before_live": "yes",
        "inputs": [], "outputs": [], "commands": [], "read_budgets": {}, "warnings": []
    });
    doc["working_tree_clean_before_live"] = serde_json::json!("yes");
    assert_invalid(
        "phase3c manifest string clean flag",
        "schemas/phase3c_run_manifest.schema.json",
        doc,
    );
}

#[test]
fn validate_named_traits_probe_positive() {
    let candidate = serde_json::json!({
        "m_quads_offset": "0x8", "size_offset": "0x10", "num_quads_offset": "0x14",
        "m_quads": "0x700000006010", "size": 3, "num_quads": 4,
        "accepted": true, "score": 8, "rejection_reasons": [],
        "checks": [check("num_quads_power_of_two", true, "4")]
    });
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 17208, "start_time": "2026-08-07T01:06:49Z" },
        "named_traits_field_offset": "0xF8",
        "samples": [{
            "index": 0,
            "q": "0x3B49F9AFE50",
            "pool_validated": true,
            "named_traits": "0x1DE2D2080B0",
            "old_generic_model": {
                "attempted": true, "entries_buffer": "0x0", "size": 0,
                "capacity": 0, "rejected": true,
                "reasons": ["entries 0x0 is not a canonical pointer"]
            },
            "named_traits_header": {
                "full_qword_at_0x10": "0x400000003",
                "qword_view": [{ "offset": "0x10", "qword": "0x400000003" }],
                "u32_view": [{ "offset": "0x10", "low32": 3, "high32": 4 }]
            },
            "candidate_layouts": [candidate.clone()],
            "selected_layout": candidate,
            "table": {
                "m_quads": "0x700000006010", "size": 3, "num_quads": 4,
                "m_quads_offset": "0x8", "size_offset": "0x10", "num_quads_offset": "0x14",
                "quad_stride": "0x20", "status": "strong_candidate",
                "checks": [check("occupied_equals_size", true, "3 == 3")]
            },
            "quad_sample": [
                { "index": 0, "status": "resolved", "name": "Entity",
                  "name_address": "0x700000010000", "namespace_address": "0x0",
                  "traits_address": "0x700000009000", "traits_readable": true },
                { "index": 3, "status": "empty" }
            ],
            "stats": { "occupied": 3, "empty": 1, "invalid": 0,
                       "size": 3, "occupied_equals_size": true },
            "registry_objects": [
                { "field": "loaded_traits", "offset": "0xF8", "address": "0x700000004000",
                  "best_layout": null, "candidate_count": 2 },
                { "field": "cached_traits", "offset": "0x100", "address": "0x700000004100",
                  "best_layout": null, "candidate_count": 2 },
                { "field": "loaded_scripts", "offset": "0x108", "address": "0x700000004200",
                  "best_layout": null, "candidate_count": 2 },
                { "field": "cached_scripts", "offset": "0x110", "address": "0x700000004300",
                  "best_layout": null, "candidate_count": 2 }
            ]
        }],
        "aggregate": {
            "samples": 5,
            "layout_offsets_stable_across_samples": true,
            "selected_m_quads_offset": "0x8",
            "selected_size_offset": "0x10",
            "selected_num_quads_offset": "0x14",
            "quad_stride": "0x20",
            "cross_registry_layout_agreement": true,
            "status": "confirmed_for_build",
            "bytes_read": 4096,
            "budget_bytes": 8388608
        },
        "warnings": []
    });
    assert_valid_data(
        "named traits probe positive",
        "schemas/named_traits_layout_probe.schema.json",
        data,
    );
}

#[test]
fn negative_named_traits_probe_rejects_bogus_status() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 1, "start_time": "x" },
        "named_traits_field_offset": "0xF8",
        "samples": [],
        "aggregate": {
            "samples": 0,
            "layout_offsets_stable_across_samples": false,
            "selected_m_quads_offset": null,
            "selected_size_offset": null,
            "selected_num_quads_offset": null,
            "quad_stride": "0x20",
            "cross_registry_layout_agreement": false,
            "status": "trust_me",
            "bytes_read": 0,
            "budget_bytes": 8388608
        },
        "warnings": []
    });
    assert_invalid(
        "named traits probe bogus status",
        "schemas/named_traits_layout_probe.schema.json",
        data,
    );
}

#[test]
fn validate_mnht_layout_profile_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 17208, "start_time": "2026-08-07T01:06:49Z" },
        "source_evidence": [
            "current_AIR_static_disassembly (PoolObject ctor RVA 0xFCCBC; MultinameTraitsHashtable ctor RVA 0x13C148)",
            "public_avmplus_PoolObject_source (m_loadedTraits/m_cachedTraits member order)",
            "historical_public_tamarin_source (MultinameHashtable Quad semantics)",
            "current_live_observation (this probe run)"
        ],
        "named_traits_field_offset": "0xF8",
        "object_address": "0x3B49F9AFE50",
        "layout": {
            "m_quads_offset": "0x8", "size_offset": "0x10", "num_quads_offset": "0x14",
            "quad_stride": "0x20", "quad_name_offset": "0x0", "quad_namespace_offset": "0x8",
            "quad_traits_offset": "0x10", "quad_metadata_offset": "0x18"
        },
        "samples": [{
            "index": 0, "q": "0x3B49F9AFE50", "named_traits": "0x700000004000",
            "m_quads": "0x700000006010", "size": 3, "num_quads": 4, "occupied": 3,
            "table_status": "strong_candidate"
        }],
        "validation": {
            "occupied_equals_size": true,
            "quad_names_resolved": true,
            "traits_validated": true,
            "class_closure_backref_ok": "checked in walk-runtime-classes, not in the layout probe"
        },
        "status": "confirmed_for_build"
    });
    assert_valid_data(
        "mnht layout profile positive",
        "schemas/multiname_traits_layout_profile.schema.json",
        data,
    );
}

#[test]
fn negative_mnht_layout_profile_rejects_missing_layout() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 1, "start_time": "x" },
        "source_evidence": [],
        "named_traits_field_offset": "0xF8",
        "object_address": null,
        "layout": null,
        "samples": [],
        "validation": {
            "occupied_equals_size": false,
            "quad_names_resolved": false,
            "traits_validated": false,
            "class_closure_backref_ok": "n/a"
        },
        "status": "unresolved"
    });
    let mut doc = data;
    doc["layout"] = serde_json::json!({
        "m_quads_offset": "0x10", "size_offset": "0x18", "num_quads_offset": "0x1C",
        "quad_stride": "0x20", "quad_name_offset": "0x0", "quad_namespace_offset": "0x8",
        "quad_traits_offset": "0x10", "quad_metadata_offset": "0x18",
        "surprise_field": "0x0"
    });
    assert_invalid(
        "mnht layout profile extra field",
        "schemas/multiname_traits_layout_profile.schema.json",
        doc,
    );
}

#[test]
fn validate_phase3c1_manifest_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "tool_version": "0.1.0",
        "git_commit": "0123456789abcdef0123456789abcdef01234567",
        "live_source_commit": "0123456789abcdef0123456789abcdef01234567",
        "created_at_utc": "2026-08-07T00:00:00Z",
        "selected_pid": 17208,
        "process_start_time": "2026-08-07T01:06:49Z",
        "working_tree_clean_before_live": true,
        "inputs": [
            { "logical_name": "runtime_fingerprint", "path": "output/live/runtime_fingerprint.json",
              "sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3" }
        ],
        "outputs": [
            { "path": "output/live/named_traits_layout_probe.json",
              "sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3" }
        ],
        "commands": [
            { "command": "cargo run -- live probe-named-traits --fingerprint output/live/runtime_fingerprint.json --out output/live/named_traits_layout_probe.json",
              "exit_code": 0,
              "started_at_utc": "2026-08-07T00:00:00Z",
              "finished_at_utc": "2026-08-07T00:00:01Z",
              "stdout": "", "stderr": "",
              "bytes_read": 4096, "budget_bytes": 8388608 }
        ],
        "read_budgets": { "named_traits_probe": 8388608 },
        "warnings": []
    });
    assert_valid_data(
        "phase3c1 manifest positive",
        "schemas/phase3c1_run_manifest.schema.json",
        data,
    );
}

#[test]
fn negative_phase3c1_manifest_rejects_bad_commit() {
    let mut doc = serde_json::json!({
        "schema_version": "1",
        "tool_version": "0.1.0",
        "live_source_commit": "0123456789abcdef0123456789abcdef01234567",
        "created_at_utc": "x",
        "selected_pid": 1,
        "process_start_time": "x",
        "working_tree_clean_before_live": true,
        "inputs": [], "outputs": [], "commands": [],
        "read_budgets": {}, "warnings": []
    });
    doc["live_source_commit"] = serde_json::json!("short");
    assert_invalid(
        "phase3c1 manifest bad commit",
        "schemas/phase3c1_run_manifest.schema.json",
        doc,
    );
}

#[test]
fn validate_semantic_traits_bridge_positive() {
    assert_valid(
        "semantic_traits_bridge.json",
        "schemas/semantic_traits_bridge.schema.json",
        "tests/fixtures/semantic_traits_bridge.json",
    );
}

#[test]
fn negative_semantic_traits_bridge_rejects_candidate_status() {
    assert_invalid(
        "semantic traits bridge candidate status",
        "schemas/semantic_traits_bridge.schema.json",
        serde_json::json!({
            "schema_version": "1",
            "abc_sha256": "ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e",
            "runtime_class_count": 815,
            "gameplay_pool_address": "0x000004A183A9D280",
            "mappings": [{
                "semantic_name": "Entity",
                "runtime_qname": "_-C1c",
                "status": "candidate",
                "traits_address": "0x000004A183EB4A88",
                "base_traits_address": "0x000004A1833D9A88",
                "pool_address": "0x000004A183A9D280",
                "instance_size": 1592,
                "instance_size_hex": "0x638",
                "runtime_status": "validated"
            }]
        }),
    );
}

#[test]
fn validate_gameplay_snapshot_positive() {
    assert_valid(
        "gameplay_snapshot.json",
        "schemas/gameplay_snapshot.schema.json",
        "tests/fixtures/gameplay_snapshot.json",
    );
}

#[test]
fn negative_gameplay_snapshot_rejects_unproven_local_status() {
    let (_, mut data) = load(
        "schemas/gameplay_snapshot.schema.json",
        "tests/fixtures/gameplay_snapshot.json",
    );
    data["final_sample"]["snapshot"]["controlled_entity"]["status"] =
        serde_json::json!("confirmed_by_vibes");
    assert_invalid(
        "gameplay snapshot unproven local status",
        "schemas/gameplay_snapshot.schema.json",
        data,
    );
}

#[test]
fn validate_ce_semantic_manifest_positive() {
    assert_valid(
        "ce_semantic_manifest.json",
        "schemas/ce_semantic_manifest.schema.json",
        "tests/fixtures/ce_semantic_manifest.json",
    );
}

#[test]
fn negative_ce_semantic_manifest_rejects_write_access() {
    let (_, mut data) = load(
        "schemas/ce_semantic_manifest.schema.json",
        "tests/fixtures/ce_semantic_manifest.json",
    );
    data["symbols"][0]["access"] = serde_json::json!("write");
    assert_invalid(
        "CE manifest write access",
        "schemas/ce_semantic_manifest.schema.json",
        data,
    );
}

#[test]
fn validate_phase5_run() {
    assert_valid(
        "phase5_run.json",
        "schemas/phase5_run.schema.json",
        "output/phase5/release_acceptance/phase5_run.json",
    );
}

#[test]
fn negative_phase5_run_rejects_bad_verdict() {
    let (_, mut data) = load(
        "schemas/phase5_run.schema.json",
        "output/phase5/release_acceptance/phase5_run.json",
    );
    data["verdict"] = serde_json::json!("MAYBE");
    assert_invalid("phase5 bad verdict", "schemas/phase5_run.schema.json", data);
}

#[test]
fn negative_phase5_run_rejects_waiting_publication() {
    let (_, mut data) = load(
        "schemas/phase5_run.schema.json",
        "output/phase5/release_acceptance/phase5_run.json",
    );
    data["publication"]["manifest"] = serde_json::json!(true);
    assert_invalid(
        "phase5 waiting cannot publish manifest",
        "schemas/phase5_run.schema.json",
        data,
    );
}

#[test]
fn validate_phase6a_operator_status() {
    assert_valid(
        "phase6a operator status",
        "schemas/phase6a_operator_status.schema.json",
        "output/phase6a/portable_smoke/runtime/operator_status.json",
    );
}

#[test]
fn negative_phase6a_operator_status_rejects_bad_state() {
    let (_, mut data) = load(
        "schemas/phase6a_operator_status.schema.json",
        "output/phase6a/portable_smoke/runtime/operator_status.json",
    );
    data["state"] = serde_json::json!("SORT_OF_READY");
    assert_invalid(
        "phase6a bad state",
        "schemas/phase6a_operator_status.schema.json",
        data,
    );
}

#[test]
fn negative_phase6a_operator_status_rejects_write_capability() {
    let (_, mut data) = load(
        "schemas/phase6a_operator_status.schema.json",
        "output/phase6a/portable_smoke/runtime/operator_status.json",
    );
    data["read_only"] = serde_json::json!(false);
    assert_invalid(
        "phase6a must remain read-only",
        "schemas/phase6a_operator_status.schema.json",
        data,
    );
}

#[test]
fn validate_phase6b_build_history() {
    assert_valid(
        "phase6b build history",
        "schemas/phase6b_build_history.schema.json",
        "output/phase6b/history/phase5.json",
    );
}

#[test]
fn validate_phase6b_same_build_diff() {
    assert_valid(
        "phase6b same build diff",
        "schemas/phase6b_build_diff.schema.json",
        "output/phase6b/history/phase4r_to_phase5.json",
    );
}

#[test]
fn validate_phase6b_changed_build_diff() {
    assert_valid(
        "phase6b changed build diff",
        "schemas/phase6b_build_diff.schema.json",
        "output/phase6b/history/phase5_to_synthetic_future.json",
    );
}

#[test]
fn negative_phase6b_history_rejects_epoch_addresses_enabled() {
    let (_, mut data) = load(
        "schemas/phase6b_build_history.schema.json",
        "output/phase6b/history/phase5.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase6b must exclude epoch addresses",
        "schemas/phase6b_build_history.schema.json",
        data,
    );
}

#[test]
fn negative_phase6b_diff_rejects_bad_status() {
    let (_, mut data) = load(
        "schemas/phase6b_build_diff.schema.json",
        "output/phase6b/history/phase4r_to_phase5.json",
    );
    data["status"] = serde_json::json!("maybe");
    assert_invalid(
        "phase6b diff bad status",
        "schemas/phase6b_build_diff.schema.json",
        data,
    );
}

#[test]
fn validate_phase6c_semantic_confidence() {
    assert_valid(
        "phase6c semantic confidence",
        "schemas/phase6c_semantic_confidence.schema.json",
        "output/phase6c/phase5_confidence.json",
    );
}

#[test]
fn validate_phase6c_same_build_transition() {
    assert_valid(
        "phase6c same build transition",
        "schemas/phase6c_confidence_transition.schema.json",
        "output/phase6c/phase4r_to_phase5_confidence.json",
    );
}

#[test]
fn validate_phase6c_changed_build_transition() {
    assert_valid(
        "phase6c changed build transition",
        "schemas/phase6c_confidence_transition.schema.json",
        "output/phase6c/phase5_to_synthetic_future_confidence.json",
    );
}

#[test]
fn negative_phase6c_confidence_rejects_unknown_level() {
    let (_, mut data) = load(
        "schemas/phase6c_semantic_confidence.schema.json",
        "output/phase6c/phase5_confidence.json",
    );
    data["semantics"][0]["confidence"] = serde_json::json!("TOTALLY_SURE");
    assert_invalid(
        "phase6c unknown confidence",
        "schemas/phase6c_semantic_confidence.schema.json",
        data,
    );
}

#[test]
fn negative_phase6c_transition_rejects_unknown_reason() {
    let (_, mut data) = load(
        "schemas/phase6c_confidence_transition.schema.json",
        "output/phase6c/phase5_to_synthetic_future_confidence.json",
    );
    data["transitions"][0]["transition"] = serde_json::json!("because_i_said_so");
    assert_invalid(
        "phase6c unknown transition",
        "schemas/phase6c_confidence_transition.schema.json",
        data,
    );
}

#[test]
fn validate_phase6d_semantic_database() {
    assert_valid(
        "phase6d semantic database",
        "schemas/phase6d_semantic_database.schema.json",
        "output/phase6d/semantic_db.json",
    );
}

#[test]
fn validate_phase6d_database_query() {
    assert_valid(
        "phase6d database query",
        "schemas/phase6d_database_query.schema.json",
        "output/phase6d/query_power.json",
    );
}

#[test]
fn negative_phase6d_database_rejects_epoch_addresses() {
    let (_, mut data) = load(
        "schemas/phase6d_semantic_database.schema.json",
        "output/phase6d/semantic_db.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase6d epoch addresses prohibited",
        "schemas/phase6d_semantic_database.schema.json",
        data,
    );
}

#[test]
fn negative_phase6d_database_rejects_non_readonly_symbol() {
    let (_, mut data) = load(
        "schemas/phase6d_semantic_database.schema.json",
        "output/phase6d/semantic_db.json",
    );
    data["symbols"][0]["access"] = serde_json::json!("write");
    assert_invalid(
        "phase6d symbols must be read-only",
        "schemas/phase6d_semantic_database.schema.json",
        data,
    );
}

#[test]
fn negative_phase6d_query_rejects_empty_term() {
    let (_, mut data) = load(
        "schemas/phase6d_database_query.schema.json",
        "output/phase6d/query_power.json",
    );
    data["term"] = serde_json::json!("");
    assert_invalid(
        "phase6d query empty term",
        "schemas/phase6d_database_query.schema.json",
        data,
    );
}

#[test]
fn validate_phase6e_power_knowledge() {
    assert_valid(
        "phase6e power knowledge",
        "schemas/phase6e_power_knowledge.schema.json",
        "output/phase6e/power_kb.json",
    );
}

#[test]
fn validate_phase6e_power_query() {
    assert_valid(
        "phase6e power query",
        "schemas/phase6e_power_query.schema.json",
        "output/phase6e/query_orbairside.json",
    );
}

#[test]
fn validate_phase6e_power_same_build_diff() {
    assert_valid(
        "phase6e same build diff",
        "schemas/phase6e_power_diff.schema.json",
        "output/phase6e/same_build_diff.json",
    );
}

#[test]
fn validate_phase6e_power_changed_build_diff() {
    assert_valid(
        "phase6e changed build diff",
        "schemas/phase6e_power_diff.schema.json",
        "output/phase6e/changed_build_diff.json",
    );
}

#[test]
fn negative_phase6e_rejects_epoch_addresses() {
    let (_, mut data) = load(
        "schemas/phase6e_power_knowledge.schema.json",
        "output/phase6e/power_kb.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase6e epoch addresses prohibited",
        "schemas/phase6e_power_knowledge.schema.json",
        data,
    );
}

#[test]
fn negative_phase6e_rejects_write_mode() {
    let (_, mut data) = load(
        "schemas/phase6e_power_knowledge.schema.json",
        "output/phase6e/power_kb.json",
    );
    data["read_only"] = serde_json::json!(false);
    assert_invalid(
        "phase6e must remain read-only",
        "schemas/phase6e_power_knowledge.schema.json",
        data,
    );
}

#[test]
fn negative_phase6e_query_rejects_empty_term() {
    let (_, mut data) = load(
        "schemas/phase6e_power_query.schema.json",
        "output/phase6e/query_orbairside.json",
    );
    data["term"] = serde_json::json!("");
    assert_invalid(
        "phase6e empty query term",
        "schemas/phase6e_power_query.schema.json",
        data,
    );
}

#[test]
fn validate_phase7a_power_identity_catalog() {
    assert_valid(
        "phase7a exhaustive power identity catalog",
        "schemas/phase7a_power_identity_catalog.schema.json",
        "output/phase7a/power_identity_catalog.json",
    );
}

#[test]
fn phase7a_power_identity_catalog_is_exhaustive_and_unique_for_pinned_build() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7a/power_identity_catalog.json").unwrap(),
    )
    .unwrap();
    let records = value["records"].as_array().unwrap();
    assert_eq!(records.len(), 3709);
    assert_eq!(value["counts"]["source_power_instances"], 3709);
    assert_eq!(value["counts"]["validated_power_instances"], 3709);
    assert_eq!(value["counts"]["identified_power_records"], 3709);
    assert_eq!(value["counts"]["rejected_power_instances"], 0);
    assert_eq!(value["counts"]["empty_or_null_names"], 0);
    let ids = records
        .iter()
        .map(|r| r["power_id"].as_u64().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    let names = records
        .iter()
        .map(|r| r["name"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), 3709);
    assert_eq!(names.len(), 3709);
}

#[test]
fn phase7a_matches_all_phase6e_identified_records() {
    let catalog: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7a/power_identity_catalog.json").unwrap(),
    )
    .unwrap();
    let phase6e: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase6e/power_kb.json").unwrap()).unwrap();
    let by_id = catalog["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["power_id"].as_u64().unwrap(), r["name"].as_str().unwrap()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let old = phase6e["powers"].as_array().unwrap();
    assert_eq!(old.len(), 520);
    for record in old {
        let id = record["power_id"].as_u64().unwrap();
        assert_eq!(by_id.get(&id).copied(), record["name"].as_str());
    }
}

#[test]
fn negative_phase7a_rejects_epoch_address_publication() {
    let (_, mut data) = load(
        "schemas/phase7a_power_identity_catalog.schema.json",
        "output/phase7a/power_identity_catalog.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7a epoch address publication prohibited",
        "schemas/phase7a_power_identity_catalog.schema.json",
        data,
    );
}

#[test]
fn validate_phase7b_complete_power_property_catalog() {
    assert_valid(
        "phase7b complete power property catalog",
        "schemas/phase7b_complete_power_property_catalog.schema.json",
        "output/phase7b/complete_power_property_catalog.json",
    );
}

#[test]
fn phase7b_complete_catalog_has_expected_provenance_partition() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7b/complete_power_property_catalog.json").unwrap(),
    )
    .unwrap();
    let records = value["records"].as_array().unwrap();
    assert_eq!(records.len(), 3709);
    let nondefault = records
        .iter()
        .filter(|r| r["property_provenance"] == "phase4n_exhaustive_nondefault_observation")
        .count();
    let defaults = records
        .iter()
        .filter(|r| r["property_provenance"] == "phase4n_exhaustive_default_by_absence")
        .count();
    assert_eq!(nondefault, 520);
    assert_eq!(defaults, 3189);
}

#[test]
fn negative_phase7b_rejects_epoch_addresses() {
    let (_, mut data) = load(
        "schemas/phase7b_complete_power_property_catalog.schema.json",
        "output/phase7b/complete_power_property_catalog.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7b epoch addresses prohibited",
        "schemas/phase7b_complete_power_property_catalog.schema.json",
        data,
    );
}

#[test]
fn validate_phase7c_itemtype_behavior_catalog() {
    assert_valid(
        "phase7c itemtype behavior catalog",
        "schemas/phase7c_itemtype_behavior_catalog.schema.json",
        "output/phase7c/itemtype_behavior_catalog.json",
    );
}

#[test]
fn validate_phase7c_live_item_snapshot() {
    assert_valid(
        "phase7c live item snapshot",
        "schemas/phase7c_live_item_snapshot.schema.json",
        "output/phase7c/live_items_training.json",
    );
}

#[test]
fn validate_phase7c_world_object_snapshot() {
    assert_valid(
        "phase7c world object snapshot",
        "schemas/phase7c_world_object_snapshot.schema.json",
        "output/phase7c/world_objects_training.json",
    );
}

#[test]
fn validate_phase7c_item_power_behavior_graph() {
    assert_valid(
        "phase7c item power graph",
        "schemas/phase7c_item_power_behavior_graph.schema.json",
        "output/phase7c/item_power_behavior_graph.json",
    );
}

#[test]
fn phase7c_item_power_graph_is_fully_resolved() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7c/item_power_behavior_graph.json").unwrap(),
    )
    .unwrap();
    assert_eq!(value["counts"]["items"], 74);
    assert_eq!(value["counts"]["edges"], 61);
    assert_eq!(value["counts"]["resolved"], 61);
    assert_eq!(value["counts"]["unresolved"], 0);
}

#[test]
fn phase7c_itemtype_catalog_is_exhaustive_for_current_build() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7c/itemtype_behavior_catalog.json").unwrap(),
    )
    .unwrap();
    assert_eq!(value["counts"]["identity_records"], 74);
    assert_eq!(value["counts"]["validated_itemtype_instances"], 74);
    assert_eq!(value["counts"]["rejected_itemtype_instances"], 0);
}

#[test]
fn negative_phase7c_itemtype_rejects_epoch_addresses() {
    let (_, mut data) = load(
        "schemas/phase7c_itemtype_behavior_catalog.schema.json",
        "output/phase7c/itemtype_behavior_catalog.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7c itemtype epoch addresses prohibited",
        "schemas/phase7c_itemtype_behavior_catalog.schema.json",
        data,
    );
}

#[test]
fn negative_phase7c_live_items_rejects_epoch_addresses() {
    let (_, mut data) = load(
        "schemas/phase7c_live_item_snapshot.schema.json",
        "output/phase7c/live_items_training.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7c live item epoch addresses prohibited",
        "schemas/phase7c_live_item_snapshot.schema.json",
        data,
    );
}

#[test]
fn validate_phase7d_animation_state_snapshot() {
    assert_valid(
        "phase7d animation state snapshot",
        "schemas/phase7d_animation_state_snapshot.schema.json",
        "output/phase7d/animation_timing_join.json",
    );
}

#[test]
fn validate_phase7d_animation_transition_idle_smoke() {
    assert_valid(
        "phase7d animation transition idle smoke",
        "schemas/phase7d_animation_transition_capture.schema.json",
        "output/phase7d/transition_idle_smoke.json",
    );
}

#[test]
fn validate_phase7d_state_mask_taxonomy() {
    assert_valid(
        "phase7d animation state mask taxonomy",
        "schemas/phase7d_animation_state_mask_taxonomy.schema.json",
        "output/phase7d/state_mask_taxonomy.json",
    );
}

#[test]
fn phase7d_exact_named_bits_are_conservative_and_expected() {
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase7d/state_mask_taxonomy.json").unwrap())
            .unwrap();
    let bits = value["exact_named_bits"].as_array().unwrap();
    assert_eq!(bits.len(), 2);
    assert!(bits
        .iter()
        .any(|bit| bit["value"] == 2 && bit["name"] == "airborne"));
    assert!(bits
        .iter()
        .any(|bit| bit["value"] == 16384 && bit["name"] == "dodge_active"));
}

#[test]
fn negative_phase7d_rejects_epoch_address_publication() {
    let (_, mut state) = load(
        "schemas/phase7d_animation_state_snapshot.schema.json",
        "output/phase7d/animation_timing_join.json",
    );
    state["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7d animation state epoch addresses prohibited",
        "schemas/phase7d_animation_state_snapshot.schema.json",
        state,
    );

    let (_, mut transition) = load(
        "schemas/phase7d_animation_transition_capture.schema.json",
        "output/phase7d/transition_idle_smoke.json",
    );
    transition["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7d transition epoch addresses prohibited",
        "schemas/phase7d_animation_transition_capture.schema.json",
        transition,
    );
}

#[test]
fn validate_phase7d_manual_attack_transition_witness() {
    assert_valid(
        "phase7d manual attack transition witness",
        "schemas/phase7d_manual_attack_transition_witness.schema.json",
        "output/phase7d/manual_attack_transition_witness.json",
    );
}

#[test]
fn phase7d_manual_attack_transition_relations_are_exact() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7d/manual_attack_transition_witness.json").unwrap(),
    )
    .unwrap();
    assert_eq!(
        value["root_power"]["start_frame"],
        value["root_power"]["first_observed_frame"]
    );
    assert_eq!(
        value["child_power"]["first_observed_frame"]
            .as_u64()
            .unwrap(),
        value["root_power"]["recovery_end_frame"].as_u64().unwrap() + 1
    );
    assert_eq!(
        value["teardown"]["power_disappeared_frame"],
        value["child_power"]["recovery_end_frame"]
    );
    assert!(
        value["teardown"]["ready_return_frame"].as_u64().unwrap()
            > value["teardown"]["power_disappeared_frame"]
                .as_u64()
                .unwrap()
    );
}

#[test]
fn negative_phase7d_manual_witness_rejects_epoch_addresses() {
    let (_, mut data) = load(
        "schemas/phase7d_manual_attack_transition_witness.schema.json",
        "output/phase7d/manual_attack_transition_witness.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7d manual witness epoch addresses prohibited",
        "schemas/phase7d_manual_attack_transition_witness.schema.json",
        data,
    );
}

#[test]
fn validate_phase7d_manual_attack_transition_capture() {
    assert_valid(
        "phase7d manual attack transition capture",
        "schemas/phase7d_animation_transition_capture.schema.json",
        "output/phase7d/manual_attack_transition_final.json",
    );
}

#[test]
fn phase7d_manual_capture_contains_power_and_returns_ready() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7d/manual_attack_transition_final.json").unwrap(),
    )
    .unwrap();
    assert!(value["active_power_sample_count"].as_u64().unwrap() > 0);
    let samples = value["samples"].as_array().unwrap();
    assert!(samples
        .iter()
        .any(|sample| sample.pointer("/power/power_id") == Some(&serde_json::json!(3500))));
    assert!(samples
        .iter()
        .any(|sample| sample.pointer("/power/power_id") == Some(&serde_json::json!(3502))));
    assert!(samples
        .iter()
        .any(
            |sample| sample.pointer("/animation/name") == Some(&serde_json::json!("Ready"))
                && sample.get("power").is_some_and(|power| power.is_null())
        ));
}

#[test]
fn validate_phase7e_animation_catalog() {
    assert_valid(
        "phase7e animation catalog",
        "schemas/phase7e_animation_catalog.schema.json",
        "output/phase7e/animation_catalog.json",
    );
}

#[test]
fn phase7e_animation_catalog_is_unique_and_expected_size() {
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase7e/animation_catalog.json").unwrap())
            .unwrap();
    assert_eq!(value["registry"]["sequence_count"], 156);
    assert_eq!(value["registry"]["unique_name_count"], 156);
    let names = value["sequences"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(names.len(), 156);
    assert!(names.contains("Ready"));
    assert!(names.contains("AttackNeutral"));
    assert!(names.contains("ReadyModeSwap"));
}

#[test]
fn validate_phase7e_animation_fallback_graph() {
    assert_valid(
        "phase7e animation fallback graph",
        "schemas/phase7e_animation_fallback_graph.schema.json",
        "output/phase7e/animation_fallback_graph.json",
    );
}

#[test]
fn phase7e_fallback_graph_counts_match_current_registry() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7e/animation_fallback_graph.json").unwrap(),
    )
    .unwrap();
    assert_eq!(value["rule_count"], 50);
    assert_eq!(value["base_present_count"], 39);
    assert_eq!(value["modeswap_present_count"], 39);
    assert_eq!(value["neither_present_count"], 11);
}

#[test]
fn negative_phase7e_rejects_epoch_address_publication() {
    let (_, mut catalog) = load(
        "schemas/phase7e_animation_catalog.schema.json",
        "output/phase7e/animation_catalog.json",
    );
    catalog["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7e animation catalog epoch addresses prohibited",
        "schemas/phase7e_animation_catalog.schema.json",
        catalog,
    );
    let (_, mut graph) = load(
        "schemas/phase7e_animation_fallback_graph.schema.json",
        "output/phase7e/animation_fallback_graph.json",
    );
    graph["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7e animation fallback graph epoch addresses prohibited",
        "schemas/phase7e_animation_fallback_graph.schema.json",
        graph,
    );
}

#[test]
fn validate_phase7f_animation_corpus() {
    assert_valid(
        "phase7f loaded animation corpus",
        "schemas/phase7f_animation_corpus.schema.json",
        "output/phase7f/animation_corpus.json",
    );
}

#[test]
fn phase7f_animation_corpus_population_is_exhaustive_for_loaded_scan() {
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase7f/animation_corpus.json").unwrap())
            .unwrap();
    assert_eq!(value["scan"]["stage2_truncated"], false);
    assert_eq!(value["summary"]["discovered_registry_instances"], 1103);
    assert_eq!(value["summary"]["unique_registry_count"], 1091);
    assert_eq!(value["summary"]["rejected_registry_instances"], 12);
    assert_eq!(value["summary"]["duplicate_registry_instances"], 0);
    assert_eq!(value["summary"]["total_sequence_records"], 6933);
    assert_eq!(value["summary"]["global_unique_sequence_names"], 4076);
    assert_eq!(value["summary"]["max_registry_sequence_count"], 725);
    assert_eq!(
        value["summary"]["unique_registry_count"].as_u64().unwrap()
            + value["summary"]["rejected_registry_instances"]
                .as_u64()
                .unwrap(),
        value["summary"]["discovered_registry_instances"]
            .as_u64()
            .unwrap()
    );
}

#[test]
fn phase7f_animation_corpus_registry_and_sequence_counts_are_self_consistent() {
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase7f/animation_corpus.json").unwrap())
            .unwrap();
    let registries = value["registries"].as_array().unwrap();
    assert_eq!(registries.len(), 1091);
    let mut keys = std::collections::BTreeSet::new();
    let mut total = 0usize;
    let mut global_names = std::collections::BTreeSet::new();
    for registry in registries {
        let key = registry["key"].as_str().unwrap();
        assert!(
            keys.insert(key.to_string()),
            "duplicate registry key: {key}"
        );
        let sequences = registry["sequences"].as_array().unwrap();
        assert_eq!(
            sequences.len(),
            registry["sequence_count"].as_u64().unwrap() as usize
        );
        let names = sequences
            .iter()
            .map(|sequence| sequence["name"].as_str().unwrap().to_string())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(names.len(), sequences.len(), "duplicate name inside {key}");
        assert_eq!(
            names.len(),
            registry["unique_name_count"].as_u64().unwrap() as usize
        );
        global_names.extend(names);
        total += sequences.len();
    }
    assert_eq!(total, 6933);
    assert_eq!(global_names.len(), 4076);
}

#[test]
fn phase7f_chakram_registry_exactly_matches_phase7e_catalog() {
    let corpus: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase7f/animation_corpus.json").unwrap())
            .unwrap();
    let phase7e: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase7e/animation_catalog.json").unwrap())
            .unwrap();
    let registry = corpus["registries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|registry| {
            registry["key"].as_str() == Some("Animation_Chakram.swf/a__ChakramAnimation")
        })
        .expect("Chakram registry missing from Phase 7F corpus");
    assert_eq!(registry["sequence_count"], 156);
    let project = |sequence: &serde_json::Value| {
        (
            sequence["sequence_id"].as_u64().unwrap(),
            sequence["name"].as_str().unwrap().to_string(),
            sequence["source_start_frame"].as_u64().unwrap(),
            sequence["total_frames"].as_u64().unwrap(),
            sequence["loop_start_frame"].as_u64().unwrap(),
            sequence["recover_frame"].as_u64().unwrap(),
            sequence["free_frame"].as_u64().unwrap(),
        )
    };
    let corpus_sequences = registry["sequences"]
        .as_array()
        .unwrap()
        .iter()
        .map(project)
        .collect::<Vec<_>>();
    let phase7e_sequences = phase7e["sequences"]
        .as_array()
        .unwrap()
        .iter()
        .map(project)
        .collect::<Vec<_>>();
    assert_eq!(corpus_sequences, phase7e_sequences);
}

#[test]
fn validate_phase7f_power_animation_corpus_coverage() {
    assert_valid(
        "phase7f power animation corpus coverage",
        "schemas/phase7f_power_animation_corpus_coverage.schema.json",
        "output/phase7f/power_animation_corpus_coverage.json",
    );
}

#[test]
fn phase7f_power_animation_coverage_is_complete_and_multiplicity_accounted() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/phase7f/power_animation_corpus_coverage.json").unwrap(),
    )
    .unwrap();
    let summary = &value["summary"];
    assert_eq!(summary["authenticated_power_types"], 3709);
    assert_eq!(summary["powers_with_cast_anim"], 1357);
    assert_eq!(summary["unique_cast_anim_names"], 1056);
    assert_eq!(summary["covered_unique_cast_anim_names"], 1056);
    assert_eq!(summary["uncovered_unique_cast_anim_names"], 0);
    assert_eq!(summary["covered_powers_with_cast_anim"], 1357);
    assert_eq!(summary["uncovered_powers_with_cast_anim"], 0);
    assert_eq!(summary["single_registry_cast_anim_names"], 938);
    assert_eq!(summary["multi_registry_cast_anim_names"], 118);
    assert_eq!(summary["max_registry_multiplicity"], 21);
    assert_eq!(
        summary["single_registry_cast_anim_names"].as_u64().unwrap()
            + summary["multi_registry_cast_anim_names"].as_u64().unwrap(),
        summary["unique_cast_anim_names"].as_u64().unwrap()
    );
    let records = value["records"].as_array().unwrap();
    assert_eq!(records.len(), 1056);
    assert!(records.iter().all(|record| {
        record["registry_count"]
            .as_u64()
            .is_some_and(|count| count >= 1)
            && record["power_count"]
                .as_u64()
                .is_some_and(|count| count >= 1)
    }));
}

#[test]
fn negative_phase7f_rejects_epoch_address_publication() {
    let (_, mut corpus) = load(
        "schemas/phase7f_animation_corpus.schema.json",
        "output/phase7f/animation_corpus.json",
    );
    corpus["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7f corpus epoch addresses prohibited",
        "schemas/phase7f_animation_corpus.schema.json",
        corpus,
    );
    let (_, mut coverage) = load(
        "schemas/phase7f_power_animation_corpus_coverage.schema.json",
        "output/phase7f/power_animation_corpus_coverage.json",
    );
    coverage["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7f coverage epoch addresses prohibited",
        "schemas/phase7f_power_animation_corpus_coverage.schema.json",
        coverage,
    );
}

#[test]
fn validate_build_scramble_entity_layout_profile() {
    assert_valid(
        "scrambled-build Entity layout profile",
        "schemas/build_scramble_entity_layout_profile.schema.json",
        "output/redump_20260825_scramble/entity_layout_profile.json",
    );
}

#[test]
fn build_scramble_entity_layout_profile_has_complete_unique_semantic_set() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/redump_20260825_scramble/entity_layout_profile.json").unwrap(),
    )
    .unwrap();
    let fields = value["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 38);
    let semantics = fields
        .iter()
        .map(|field| field["semantic"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(semantics.len(), 38);
    let by_semantic = fields
        .iter()
        .map(|field| (field["semantic"].as_str().unwrap(), field))
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(by_semantic["entity_id"]["new_offset_hex"], "0x268");
    assert_eq!(by_semantic["position_store"]["new_offset_hex"], "0x2E0");
    assert_eq!(by_semantic["input_controller"]["new_offset_hex"], "0x388");
    assert_eq!(by_semantic["power_handler"]["new_offset_hex"], "0x4C8");
    assert_eq!(by_semantic["game_backref"]["new_offset_hex"], "0x518");
}

#[test]
fn negative_build_scramble_entity_layout_profile_rejects_epoch_address_publication() {
    let (_, mut data) = load(
        "schemas/build_scramble_entity_layout_profile.schema.json",
        "output/redump_20260825_scramble/entity_layout_profile.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "scrambled-build Entity layout must remain address-free",
        "schemas/build_scramble_entity_layout_profile.schema.json",
        data,
    );
}

#[test]
fn validate_phase7ef_post_scramble_compatibility() {
    assert_valid(
        "phase7ef post-scramble compatibility",
        "schemas/phase7ef_post_scramble_compatibility.schema.json",
        "output/redump_20260825_scramble/phase7ef_post_scramble_compatibility.json",
    );
}

#[test]
fn phase7ef_post_scramble_semantics_are_stable_and_fully_covered() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/redump_20260825_scramble/phase7ef_post_scramble_compatibility.json")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(value["power_identity"]["differences"], 0);
    assert_eq!(
        value["power_animation_links"]["stable_field_differences"],
        0
    );
    assert_eq!(
        value["animation_corpus"]["shared_registry_keys"],
        value["animation_corpus"]["shared_stable_content_exact"]
    );
    assert_eq!(
        value["animation_corpus"]["sequence_id_only_differences"],
        47
    );
    assert_eq!(value["coverage"]["covered_unique_cast_anim_names"], 1056);
    assert_eq!(value["coverage"]["uncovered_unique_cast_anim_names"], 0);
    assert_eq!(value["coverage"]["covered_powers_with_cast_anim"], 1357);
    assert_eq!(value["coverage"]["uncovered_powers_with_cast_anim"], 0);
}

#[test]
fn negative_phase7ef_rejects_epoch_address_publication() {
    let (_, mut data) = load(
        "schemas/phase7ef_post_scramble_compatibility.schema.json",
        "output/redump_20260825_scramble/phase7ef_post_scramble_compatibility.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7ef compatibility must remain address-free",
        "schemas/phase7ef_post_scramble_compatibility.schema.json",
        data,
    );
}

#[test]
fn validate_phase7g_legend_weapon_signature_catalog() {
    assert_valid(
        "phase7g legend weapon signature catalog",
        "schemas/phase7g_legend_weapon_signature_catalog.schema.json",
        "output/redump_20260825_scramble/legend_weapon_signature_catalog.json",
    );
}

#[test]
fn phase7g_all_playable_legends_and_signatures_are_resolved() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/redump_20260825_scramble/legend_weapon_signature_catalog.json")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(value["summary"]["playable_randomable_legends"], 70);
    assert_eq!(value["summary"]["unique_base_weapons"], 15);
    assert_eq!(value["summary"]["signature_slots"], 420);
    assert_eq!(value["summary"]["resolved_signature_power_ids"], 420);
    assert_eq!(value["summary"]["unresolved_signature_power_ids"], 0);
    for legend in value["legends"].as_array().unwrap() {
        assert_eq!(legend["stats"]["sum"], 22);
        assert_eq!(legend["weapons"].as_array().unwrap().len(), 2);
        assert_eq!(legend["signatures"].as_array().unwrap().len(), 6);
    }
}

#[test]
fn negative_phase7g_rejects_epoch_address_publication() {
    let (_, mut data) = load(
        "schemas/phase7g_legend_weapon_signature_catalog.schema.json",
        "output/redump_20260825_scramble/legend_weapon_signature_catalog.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7g must remain address-free",
        "schemas/phase7g_legend_weapon_signature_catalog.schema.json",
        data,
    );
}

#[test]
fn validate_phase7h_world_game_mode_catalog() {
    assert_valid(
        "phase7h world game-mode catalog",
        "schemas/phase7h_world_game_mode_catalog.schema.json",
        "output/redump_20260825_scramble/world_game_mode_catalog.json",
    );
}

#[test]
fn phase7h_all_packaged_maps_and_mode_relations_are_accounted_for() {
    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read("output/redump_20260825_scramble/world_game_mode_catalog.json").unwrap(),
    )
    .unwrap();
    assert_eq!(value["summary"]["packaged_level_descs"], 120);
    assert_eq!(value["summary"]["game_mode_definitions"], 167);
    assert_eq!(value["summary"]["game_mode_scoring_refs_unresolved"], 0);
    assert_eq!(value["summary"]["game_mode_level_set_refs_unresolved"], 0);
    assert_eq!(value["levels"].as_array().unwrap().len(), 120);
    assert_eq!(value["packaging_repairs"].as_array().unwrap().len(), 1);
}

#[test]
fn negative_phase7h_rejects_epoch_address_publication() {
    let (_, mut data) = load(
        "schemas/phase7h_world_game_mode_catalog.schema.json",
        "output/redump_20260825_scramble/world_game_mode_catalog.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7h must remain address-free",
        "schemas/phase7h_world_game_mode_catalog.schema.json",
        data,
    );
}

#[test]
fn validate_phase7i_read_only_ce_restart_self_healing_acceptance() {
    assert_valid(
        "phase7i read-only CE restart self-healing acceptance",
        "schemas/phase7i_read_only_ce_restart_self_healing_acceptance.schema.json",
        "output/phase7i/phase7i_acceptance.json",
    );
}

#[test]
fn phase7i_rebind_is_complete_read_only_and_build_aware() {
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read("output/phase7i/phase7i_acceptance.json").unwrap())
            .unwrap();
    assert_eq!(value["rebind"]["step_count"], 9);
    assert_eq!(value["rebind"]["passed_steps"], 9);
    assert_eq!(value["manifest_acceptance"]["symbol_count"], 112);
    assert_eq!(value["manifest_acceptance"]["read_only_symbol_count"], 112);
    assert_eq!(
        value["manifest_acceptance"]["legacy_executable_step_hits"],
        0
    );
    assert_eq!(value["ct_acceptance"]["forbidden_mutation_api_hits"], 0);
    assert_eq!(value["build"]["entity_layout_profile"], "scrambled_ada232");
    assert_eq!(value["semantic_roots"]["entity_qname"], "_-T13");
    assert_eq!(value["semantic_roots"]["power_object_qname"], "_-g4O");
    assert_eq!(value["semantic_roots"]["input_controller_qname"], "_-X2Z");
}

#[test]
fn negative_phase7i_rejects_epoch_address_publication() {
    let (_, mut data) = load(
        "schemas/phase7i_read_only_ce_restart_self_healing_acceptance.schema.json",
        "output/phase7i/phase7i_acceptance.json",
    );
    data["epoch_local_addresses_included"] = serde_json::json!(true);
    assert_invalid(
        "phase7i acceptance must remain address-free",
        "schemas/phase7i_read_only_ce_restart_self_healing_acceptance.schema.json",
        data,
    );
}

// Exact-build schema regressions: observed address-free current provenance is
// combined with the existing synthetic snapshot/epoch fixtures. No live process
// addresses are committed in these fixtures.
fn current_schema_fixture() -> serde_json::Value {
    let mut snapshot: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/gameplay_snapshot.json")).unwrap();
    let provenance: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/current_build_provenance.json")).unwrap();
    for key in [
        "gameplay_abc_sha256",
        "entity_layout_profile",
        "static_semantic_provenance",
    ] {
        snapshot[key] = provenance[key].clone();
    }
    fn migrate_roots(value: &mut serde_json::Value) {
        if let Some(object) = value.as_object_mut() {
            if object.contains_key("roster_field_offset") {
                object.insert("roster_field_offset".into(), serde_json::json!("0x598"));
            }
            if let Some(controlled) = object
                .get_mut("controlled_entity")
                .and_then(serde_json::Value::as_object_mut)
            {
                if controlled.contains_key("field_offset") {
                    controlled.insert("field_offset".into(), serde_json::json!("0x620"));
                }
            }
            for child in object.values_mut() {
                migrate_roots(child);
            }
        } else if let Some(array) = value.as_array_mut() {
            for child in array {
                migrate_roots(child);
            }
        }
    }
    migrate_roots(&mut snapshot);
    snapshot
}

#[test]
fn current_build_snapshot_schema_accepts_current_entity_provenance() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../schemas/gameplay_snapshot.schema.json")).unwrap();
    let compiled = JSONSchema::compile(&schema).unwrap();
    let snapshot = current_schema_fixture();
    if let Err(errors) = compiled.validate(&snapshot) {
        panic!(
            "current snapshot schema: {}",
            errors.map(|e| e.to_string()).collect::<Vec<_>>().join("; ")
        );
    };
}

#[test]
fn current_build_snapshot_schema_rejects_mixed_old_offsets_and_profile() {
    for (pointer, stale) in [
        (
            "/static_semantic_provenance/entity_identity/entity_id_offset",
            "0x264",
        ),
        (
            "/static_semantic_provenance/entity_position/store_offset",
            "0x3E0",
        ),
        (
            "/static_semantic_provenance/movement_state/velocity_x_register",
            "build_scoped@0x258 -> position-store Number register",
        ),
        ("/entity_layout_profile/name", "scrambled_ada232"),
    ] {
        let mut snapshot = current_schema_fixture();
        *snapshot.pointer_mut(pointer).unwrap() = serde_json::json!(stale);
        assert_invalid(
            "current-build mixed provenance",
            "schemas/gameplay_snapshot.schema.json",
            snapshot,
        );
    }
}

fn current_ce_schema_fixture() -> serde_json::Value {
    let mut manifest: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/ce_semantic_manifest.json")).unwrap();
    let stable: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/current_build_ce_stable.json")).unwrap();
    for (key, value) in stable.as_object().unwrap() {
        manifest[key] = value.clone();
    }
    manifest["epoch_evidence"]["type_traits"] = serde_json::Value::Array(stable["semantic_types"].as_array().unwrap().iter().enumerate().map(|(i, item)| {
        serde_json::json!({"qname": item["qname"], "instance_size": item["instance_size"], "epoch_traits_address": format!("0x{:016X}", 0x0000_04A1_8310_0000u64 + i as u64 * 8)})
    }).collect());
    manifest
}

#[test]
fn current_build_ce_schema_accepts_current_hash_types_and_offsets() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../schemas/ce_semantic_manifest.schema.json")).unwrap();
    let compiled = JSONSchema::compile(&schema).unwrap();
    let manifest = current_ce_schema_fixture();
    if let Err(errors) = compiled.validate(&manifest) {
        panic!(
            "current CE schema: {}",
            errors.map(|e| e.to_string()).collect::<Vec<_>>().join("; ")
        );
    };
}

const BUILD_8771A971_SHA256: &str =
    "8771a9711717d9a3b32afd0c2f6424fd945ae235c012df87752361690d423e82";

// Build 8771a971 provenance as emitted by probe-gameplay-snapshot for the
// statically derived ENTITY_LAYOUT_8771A971 (address-free).
fn build_8771a971_schema_fixture() -> serde_json::Value {
    let mut snapshot = current_schema_fixture();
    snapshot["gameplay_abc_sha256"] = serde_json::json!(BUILD_8771A971_SHA256);
    snapshot["entity_layout_profile"] =
        serde_json::json!({"name": "build_8771a971", "gameplay_abc_sha256": BUILD_8771A971_SHA256});
    for (pointer, value) in [
        (
            "/static_semantic_provenance/game_state_flags/offset",
            "0x21C",
        ),
        (
            "/static_semantic_provenance/entity_identity/entity_id_offset",
            "0x258",
        ),
        (
            "/static_semantic_provenance/entity_identity/team_id_offset",
            "0x198",
        ),
        (
            "/static_semantic_provenance/entity_position/store_offset",
            "0x2E0",
        ),
        (
            "/static_semantic_provenance/entity_position/x_register_offset",
            "0x19C",
        ),
        (
            "/static_semantic_provenance/entity_position/y_register_offset",
            "0x3C",
        ),
        (
            "/static_semantic_provenance/movement_state/velocity_x_register",
            "build_scoped@0x15C -> position-store Number register",
        ),
        (
            "/static_semantic_provenance/movement_state/velocity_y_register",
            "build_scoped@0x2CC -> position-store Number register",
        ),
        (
            "/static_semantic_provenance/movement_state/facing",
            "build_scoped randomized bool @0x234",
        ),
        (
            "/static_semantic_provenance/movement_state/airborne",
            "build_scoped randomized bool @0x20",
        ),
        (
            "/static_semantic_provenance/movement_state/air_jump_counter",
            "encoded@0x29C XOR key@0x24; max=2",
        ),
        (
            "/static_semantic_provenance/movement_state/dodge_active",
            "build_scoped randomized bool @0x58",
        ),
        (
            "/static_semantic_provenance/movement_state/dodge_direction",
            "build_scoped@0x274",
        ),
        (
            "/static_semantic_provenance/movement_state/dodge_type",
            "build_scoped@0x268",
        ),
        (
            "/static_semantic_provenance/entity_status/state_id",
            "build_scoped@0x254",
        ),
        (
            "/static_semantic_provenance/entity_status/stunned",
            "build_scoped randomized bool @0x1F4",
        ),
        (
            "/static_semantic_provenance/entity_status/game_settings",
            "GameType._-r1g@0x558:_-r1M",
        ),
        (
            "/static_semantic_provenance/entity_status/starting_lives",
            "_-r1M._-U4N@0x28",
        ),
    ] {
        *snapshot
            .pointer_mut(pointer)
            .unwrap_or_else(|| panic!("fixture missing {pointer}")) = serde_json::json!(value);
    }
    snapshot
}

#[test]
fn build_8771a971_snapshot_schema_accepts_derived_provenance() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../schemas/gameplay_snapshot.schema.json")).unwrap();
    let compiled = JSONSchema::compile(&schema).unwrap();
    let snapshot = build_8771a971_schema_fixture();
    if let Err(errors) = compiled.validate(&snapshot) {
        panic!(
            "8771a971 snapshot schema: {}",
            errors.map(|e| e.to_string()).collect::<Vec<_>>().join("; ")
        );
    };
}

#[test]
fn build_8771a971_snapshot_schema_rejects_cloned_25942757_offsets() {
    for (pointer, stale) in [
        (
            "/static_semantic_provenance/entity_identity/entity_id_offset",
            "0x260",
        ),
        (
            "/static_semantic_provenance/entity_position/store_offset",
            "0x430",
        ),
        (
            "/static_semantic_provenance/game_state_flags/offset",
            "0x218",
        ),
        (
            "/static_semantic_provenance/entity_status/state_id",
            "build_scoped@0x25C",
        ),
        (
            "/static_semantic_provenance/movement_state/air_jump_counter",
            "encoded@0x2A4 XOR key@0x1F8; max=2",
        ),
        ("/entity_layout_profile/name", "build_25942757"),
    ] {
        let mut snapshot = build_8771a971_schema_fixture();
        *snapshot.pointer_mut(pointer).unwrap() = serde_json::json!(stale);
        assert_invalid(
            "8771a971 snapshot carrying 25942757 provenance",
            "schemas/gameplay_snapshot.schema.json",
            snapshot,
        );
    }
}

#[test]
fn build_25942757_snapshot_schema_rejects_8771a971_offsets() {
    for (pointer, foreign) in [
        (
            "/static_semantic_provenance/entity_identity/entity_id_offset",
            "0x258",
        ),
        (
            "/static_semantic_provenance/entity_position/store_offset",
            "0x2E0",
        ),
        (
            "/static_semantic_provenance/game_state_flags/offset",
            "0x21C",
        ),
        ("/entity_layout_profile/name", "build_8771a971"),
    ] {
        let mut snapshot = current_schema_fixture();
        *snapshot.pointer_mut(pointer).unwrap() = serde_json::json!(foreign);
        assert_invalid(
            "25942757 snapshot carrying 8771a971 provenance",
            "schemas/gameplay_snapshot.schema.json",
            snapshot,
        );
    }
}

#[test]
fn snapshot_schema_rejects_entity_state_ids_above_nine() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../schemas/gameplay_snapshot.schema.json")).unwrap();
    let state_max =
        &schema["$defs"]["entity_status"]["properties"]["entity_state_id"]["anyOf"][1]["maximum"];
    assert_eq!(state_max, &serde_json::json!(9));
}

fn build_8771a971_ce_schema_fixture() -> serde_json::Value {
    let mut manifest = current_ce_schema_fixture();
    manifest["gameplay_abc_sha256"] = serde_json::json!(BUILD_8771A971_SHA256);
    manifest["entity_layout_profile"] = serde_json::json!("build_8771a971");
    manifest["root_recovery"]["game_type_qname"] = serde_json::json!("_-63d");
    manifest["root_recovery"]["camera_qname"] = serde_json::json!("_-t4Q");
    manifest
}

#[test]
fn build_8771a971_ce_schema_accepts_its_roots_and_rejects_25942757_qnames() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../schemas/ce_semantic_manifest.schema.json")).unwrap();
    let compiled = JSONSchema::compile(&schema).unwrap();
    let manifest = build_8771a971_ce_schema_fixture();
    if let Err(errors) = compiled.validate(&manifest) {
        panic!(
            "8771a971 CE schema: {}",
            errors.map(|e| e.to_string()).collect::<Vec<_>>().join("; ")
        );
    };
    for (key, stale) in [
        ("game_type_qname", "_-h3U"),
        ("camera_qname", "_-Ky"),
        ("roster_offset", "0x580"),
    ] {
        let mut manifest = build_8771a971_ce_schema_fixture();
        manifest["root_recovery"][key] = serde_json::json!(stale);
        assert_invalid(
            "8771a971 CE root with foreign value",
            "schemas/ce_semantic_manifest.schema.json",
            manifest,
        );
    }
    let mut manifest = build_8771a971_ce_schema_fixture();
    manifest["entity_layout_profile"] = serde_json::json!("build_25942757");
    assert_invalid(
        "8771a971 CE manifest with 25942757 profile",
        "schemas/ce_semantic_manifest.schema.json",
        manifest,
    );
}

#[test]
fn current_build_ce_schema_rejects_mixed_legacy_roots() {
    for (key, stale) in [
        ("roster_offset", "0x580"),
        ("local_entity_offset", "0x600"),
        ("entity_qname", "_-C1c"),
        ("camera_qname", "_-W1X"),
    ] {
        let mut manifest = current_ce_schema_fixture();
        manifest["root_recovery"][key] = serde_json::json!(stale);
        assert_invalid(
            "current-build mixed CE root",
            "schemas/ce_semantic_manifest.schema.json",
            manifest,
        );
    }
}
