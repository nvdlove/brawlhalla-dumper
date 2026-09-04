#!/usr/bin/env python3
"""Phase 3A: design artifacts — CLI contract, validation plan, schemas.

Deterministic outputs (no timestamps):
  output/phase3b_cli_contract.json
  output/phase3b_validation_plan.json
  schemas/runtime_fingerprint.schema.json
  schemas/runtime_candidate.schema.json
  schemas/runtime_validation.schema.json
  schemas/readonly_snapshot.schema.json
  schemas/phase3b_cli_contract.schema.json
  output/examples/*.example.json
"""
import io
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(ROOT, "output")
SCHEMAS = os.path.join(ROOT, "schemas")
EXAMPLES = os.path.join(OUT, "examples")

EXIT_CODES = {
    0: "success",
    2: "usage/configuration error",
    10: "process not found",
    11: "architecture unsupported",
    12: "module not found",
    13: "build fingerprint unknown",
    14: "anchor validation failed",
    15: "runtime not ready",
    16: "no active match",
    17: "roster not validated",
    18: "local player not validated",
    19: "stale snapshot",
    20: "memory read failed",
    21: "schema/output error",
}


def cli_commands():
    c = []
    # 1
    c.append({
        "name": "live fingerprint",
        "purpose": "Identify the Brawlhalla process and the Adobe AIR module and record the full runtime fingerprint (PID, start time, exe/AIR hashes, PE timestamps).",
        "required_process_state": ["NoProcess -> ProcessFound -> ModulesFingerprinting"],
        "inputs": ["--pid (optional)", "--all (optional)"],
        "read_only_apis": ["process enumeration", "OpenProcess (PROCESS_QUERY_LIMITED_INFORMATION)", "ReadProcessMemory (module/PE headers only)", "CloseHandle"],
        "outputs": ["runtime_fingerprint.json"],
        "exit_codes": [0, 2, 10, 11, 12, 20, 21],
        "timeout_seconds": 30,
        "max_bytes_read": 1048576,
        "validation_gates": ["exe sha256 present", "AIR module hash present", "module sizes within bounds"],
        "behavior_when_not_running": "exit 10: process not found",
        "behavior_when_no_active_match": "n/a — no game structures are touched",
        "behavior_on_stale_pointer": "n/a — no object pointers are read",
        "behavior_on_build_mismatch": "exit 13: build fingerprint unknown; historical anchors are not trusted",
    })
    # 2
    c.append({
        "name": "live validate-air-anchors",
        "purpose": "Validate at least two independent AIR runtime anchor candidates (e.g. PLAYERAVMCORE_SLOT_RVA and HOST_SLOT_RVA) against the running module; never trust historical RVAs on an unknown build.",
        "required_process_state": ["ModulesFingerprinting -> RuntimeAnchorCandidate -> RuntimeValidated"],
        "inputs": ["--fingerprint <json>"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "VirtualQueryEx", "CloseHandle"],
        "outputs": ["anchor_validation.json", "runtime_anchor_profile.json"],
        "exit_codes": [0, 10, 12, 13, 14, 15, 20, 21],
        "timeout_seconds": 30,
        "max_bytes_read": 16777216,
        "validation_gates": ["AIR module hash matches a known profile", "RVA within module image", "candidate pointers canonical", "vtable entries point into executable regions", "two independent chains agree"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "n/a",
        "behavior_on_stale_pointer": "exit 19: stale snapshot; re-run",
        "behavior_on_build_mismatch": "exit 13: no profile matches the AIR hash; anchors refused",
    })
    # 3
    c.append({
        "name": "live inspect-runtime",
        "purpose": "Report PlayerAvmCore / PlayerToplevel / PoolObject candidates through the validated AIR anchors and the QName/Traits walker when pinned fields are available.",
        "required_process_state": ["RuntimeValidated"],
        "inputs": ["--fingerprint <json>", "--anchors <json>"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "VirtualQueryEx", "CloseHandle"],
        "outputs": ["runtime_inspect.json"],
        "exit_codes": [0, 10, 13, 14, 15, 19, 20, 21],
        "timeout_seconds": 60,
        "max_bytes_read": 67108864,
        "validation_gates": ["anchor candidates already validated", "every structure used has pinned fields or an explicit fallback"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "n/a",
        "behavior_on_stale_pointer": "exit 19",
        "behavior_on_build_mismatch": "exit 13",
    })
    # 4
    c.append({
        "name": "live inspect-game",
        "purpose": "Find and validate a GameType instance via the ranked strategies (runtime traits route first, then graph consistency, then historical roots, then bounded scan).",
        "required_process_state": ["RuntimeValidated -> GameCandidate -> GameValidated"],
        "inputs": ["--fingerprint <json>", "--anchors <json>", "--strategy A|B|C|D (optional)"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "VirtualQueryEx", "CloseHandle"],
        "outputs": ["game_type.json"],
        "exit_codes": [0, 10, 13, 14, 15, 16, 19, 20, 21],
        "timeout_seconds": 60,
        "max_bytes_read": 134217728,
        "validation_gates": ["GameType vtable plausible", "entities vector candidate validated", "localPlayer field readable", "cameraSettings ambiguity resolved by type/back-reference, not name"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "exit 16",
        "behavior_on_stale_pointer": "exit 19",
        "behavior_on_build_mismatch": "exit 13",
    })
    # 5
    c.append({
        "name": "live inspect-roster",
        "purpose": "Enumerate the current Entity roster from GameType.entities, validating the Vector layout candidates and every element.",
        "required_process_state": ["GameValidated -> RosterCandidate -> RosterValidated"],
        "inputs": ["--game <json>", "--roster-limit N (configurable bound)"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "VirtualQueryEx", "CloseHandle"],
        "outputs": ["roster.json"],
        "exit_codes": [0, 10, 15, 16, 17, 19, 20, 21],
        "timeout_seconds": 30,
        "max_bytes_read": 67108864,
        "validation_gates": ["length <= capacity", "length <= configured roster bound", "data pointer readable when length > 0", "elements pass Entity validation", "all accepted entities point at the same GameType", "RosterLayoutUnverified reported instead of an empty roster when the layout is unknown"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "exit 16",
        "behavior_on_stale_pointer": "exit 19",
        "behavior_on_build_mismatch": "exit 13",
    })
    # 6
    c.append({
        "name": "live inspect-local-player",
        "purpose": "Validate GameType.localPlayer against the roster (must appear among elements and pass Entity validation).",
        "required_process_state": ["RosterValidated -> LocalPlayerValidated"],
        "inputs": ["--roster <json>"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "CloseHandle"],
        "outputs": ["local_player.json"],
        "exit_codes": [0, 10, 16, 17, 18, 19, 20, 21],
        "timeout_seconds": 30,
        "max_bytes_read": 16777216,
        "validation_gates": ["localPlayer appears exactly once in roster", "Entity validation passes", "Game back-reference consistent"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "exit 16",
        "behavior_on_stale_pointer": "exit 19",
        "behavior_on_build_mismatch": "exit 13",
    })
    # 7
    c.append({
        "name": "live inspect-camera",
        "purpose": "Validate the CameraController candidate: Game back-reference, cameraBounds readability, cameraZoom finite; resolves the duplicate cameraSettings name by evidence, never by name alone.",
        "required_process_state": ["GameValidated"],
        "inputs": ["--game <json>"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "CloseHandle"],
        "outputs": ["camera.json"],
        "exit_codes": [0, 10, 15, 16, 19, 20, 21],
        "timeout_seconds": 30,
        "max_bytes_read": 16777216,
        "validation_gates": ["CameraController.Game @ 0x80 == the validated GameType", "cameraBounds readable", "cameraZoom finite", "field selected by declared type + vtable + back-reference"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "exit 16",
        "behavior_on_stale_pointer": "exit 19",
        "behavior_on_build_mismatch": "exit 13",
    })
    # 8
    c.append({
        "name": "live validate-stable-refs",
        "purpose": "Run the four stable-reference experiments (0x5D8 damage, 0x490/0x488 platform pair, 0x4C0 inputHandler/VisualBase conflict, 0x3E8 loadouts/HeroType conflict) across match epochs.",
        "required_process_state": ["LocalPlayerValidated"],
        "inputs": ["--roster <json>", "--epochs N"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "CloseHandle"],
        "outputs": ["stable_ref_validation.json"],
        "exit_codes": [0, 10, 16, 17, 18, 19, 20, 21],
        "timeout_seconds": 300,
        "max_bytes_read": 67108864,
        "validation_gates": ["damage finite and tracks displayed damage", "platform pointers recorded across jump/land/move/respawn", "0x4C0 and 0x3E8 remain semantic_conflict until empirical evidence decides", "conclusions tagged with epoch + confidence"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "exit 16",
        "behavior_on_stale_pointer": "exit 19",
        "behavior_on_build_mismatch": "exit 13",
    })
    # 9
    c.append({
        "name": "live snapshot",
        "purpose": "Capture one coherent read-only snapshot: fingerprint + game + roster + local player + camera + stable refs, tagged with the epoch; re-read the root identity before/after and discard torn snapshots.",
        "required_process_state": ["LocalPlayerValidated"],
        "inputs": ["--all (implicit dependencies)", "--out <json>"],
        "read_only_apis": ["OpenProcess (PROCESS_VM_READ)", "ReadProcessMemory", "VirtualQueryEx", "CloseHandle"],
        "outputs": ["readonly_snapshot.json"],
        "exit_codes": [0, 10, 16, 17, 18, 19, 20, 21],
        "timeout_seconds": 60,
        "max_bytes_read": 134217728,
        "validation_gates": ["root identity stable before/after", "bounded retries (default 3)", "single epoch across the snapshot", "all statuses recorded per field"],
        "behavior_when_not_running": "exit 10",
        "behavior_when_no_active_match": "exit 16",
        "behavior_on_stale_pointer": "exit 19",
        "behavior_on_build_mismatch": "exit 13",
    })
    return c


def validation_plan():
    return {
        "schema_version": "1",
        "purpose": "Design contract for read-only live validation. No field becomes confirmed from a single source; supporting heuristics (damage in range, small playerID) are never identity proof.",
        "validation_hierarchy": {
            "level_0_module": [
                "RVA < module size",
                "module base + RVA does not overflow",
                "result lies inside the module image",
                "target page readable",
            ],
            "level_1_pointer": [
                "non-null",
                "canonical x64 user-mode address",
                "8-byte aligned when appropriate",
                "target region committed and readable",
                "address + required span does not overflow",
            ],
            "level_2_vtable": [
                "read object[0]",
                "vtable pointer canonical",
                "vtable points into the expected module image or an approved executable/read-only region",
                "first required vtable entries point into executable module regions",
                "historical vtable RVA is supporting evidence only",
            ],
            "level_3_structure": [
                "several independent fields readable and coherent (IDs, team, damage, game back-reference)",
            ],
            "level_4_relationship": [
                "Entity.Game -> same GameType for roster members",
                "GameType.localPlayer -> an Entity in GameType.entities",
                "CameraController.Game -> same GameType",
                "Entity IDs distinct where expected",
                "localPlayer pointer appears exactly once in roster",
            ],
            "level_5_temporal": [
                "values remain coherent across multiple read snapshots within one match epoch",
                "epoch mismatch invalidates the cache",
            ],
        },
        "entity_validation": {
            "checks": [
                "pointer readable for the minimum expected object span",
                "object vtable plausible",
                "Entity.Game @ 0x518 is a readable pointer",
                "playerID @ 0x170 readable",
                "entityID @ 0x25C readable",
                "teamIndex @ 0x1B0 readable",
                "damage @ 0x5D8 is a finite Number/double",
                "Game relation is consistent",
                "candidate appears in roster when the roster is available",
            ],
            "statuses": [
                "confirmed_for_snapshot", "high_confidence", "candidate", "stale", "rejected", "unreadable",
            ],
            "supporting_evidence_not_proof": [
                "damage being between 0 and 1000 is supporting evidence, not identity proof",
                "playerID being small is supporting evidence, not identity proof",
            ],
        },
        "position_encoding": {
            "static_types": {"posX": "uint @ 0x23C", "posY": "uint @ 0x238"},
            "policy": "Do not assume the raw u32 is IEEE754 float; record raw u32, signed i32 interpretation, f32 bit reinterpretation, and a possible fixed-point interpretation; only promote an interpretation after observed evidence.",
            "experiments": [
                "stand still",
                "move horizontally",
                "jump vertically",
                "return near starting position",
                "compare local and remote entity changes",
            ],
            "acceptance": "an interpretation is promoted only when it correlates with movement across multiple match epochs",
        },
        "roster_discovery": {
            "vector_layout_candidates": {
                "data": "+0x18 (candidate)",
                "length": "+0x20 (candidate)",
                "capacity": "+0x24 (candidate)",
                "status": "candidate hints; must be empirically validated; never hardcode",
            },
            "validation": [
                "length <= capacity",
                "length within a sane roster-specific bound (configurable)",
                "data pointer readable when length > 0",
                "element pointers canonical/readable",
                "elements pass Entity validation",
                "localPlayer appears among elements",
                "all accepted Entities point to the same GameType",
            ],
            "unknown_layout_behavior": "report RosterLayoutUnverified instead of fabricating an empty roster",
        },
        "game_type_discovery": {
            "strategies": {
                "A": "runtime class/traits route (QName -> ClassClosure -> Traits -> slots); preferred long-term when Tamarin pins are validated",
                "B": "known Entity -> Game relation (Entity + 0x518 -> GameType), then validate localPlayer/entities; strong graph-consistency route, needs an initial Entity",
                "C": "roster/session historical roots only when the AIR/game fingerprint and independent validations support them",
                "D": "read-only bounded heap scan (readable committed regions, plausible vtable, Entity fingerprint, Game relation, IDs, damage, historical vtable support); strict byte/time limits; fallback only",
            },
            "ranking": ["A (preferred)", "B (strong)", "C (only with fingerprint support)", "D (fallback, bounded)"],
        },
        "camera_validation": {
            "graph": [
                "GameType -> candidate CameraController field",
                "CameraController.Game @ 0x80 must point back to the same GameType",
                "cameraBounds @ 0x68 readable",
                "cameraZoom @ 0xD0 finite",
            ],
            "duplicate_name_policy": "GameType has two cameraSettings fields (LessonManager @ 0x4A8 and CameraController @ 0x608); select by declared-type evidence, pointer/vtable evidence, back-reference, and zoom/bounds plausibility — never by name alone.",
            "historical_chains": "minioffsets.txt camera pointer chains remain reference-only until live validated",
        },
        "stable_reference_experiments": {
            "0x5D8": {
                "static_identity": "Entity.damage:Number",
                "experiment": "training/offline match; capture at 0 damage; receive damage; capture again; reset/respawn; repeat across at least 3 fresh process or match epochs",
                "acceptance": ["finite double", "changes with displayed damage", "same offset for multiple Entities", "resets coherently"],
            },
            "0x490": {
                "static_identity": "prevGroundPlatform (0x490) / groundPlatform (0x488)",
                "user_label": "CurrentFloorPtr/Platform",
                "experiment": "stand on platform; jump; land on same platform; move to different platform; walk off edge; respawn",
                "acceptance": "determine empirically whether 0x488 = current / 0x490 = previous or another runtime semantic exists; the user label does not automatically win",
            },
            "0x4C0": {
                "static_identity": "Entity.inputHandler:InputPowerHandler",
                "user_label": "VisualBase",
                "experiment": "inspect pointer/vtable identity, object class evidence, lifetime relative to Entity, change with control/input state, display/visual behavior",
                "acceptance": "semantic_conflict until proven",
            },
            "0x3E8": {
                "static_identity": "Entity.loadouts:Vector.<Loadout>",
                "user_label": "HeroType/Legend pointer",
                "experiment": "validate whether the object is vector-like; read candidate length/data only after vector layout validation; compare across legends/loadouts",
                "acceptance": "not called a direct HeroType pointer unless live evidence demonstrates it",
            },
        },
        "runtime_walker_audit": {
            "route": [
                "PlayerAvmCore -> PlayerToplevel / PoolObject / Domain",
                "namespace / multiname resolver",
                "Traits registry -> class Traits",
                "ClassClosure / VTable -> slot metadata",
                "live object candidate",
            ],
            "structures": [
                {
                    "name": "PlayerAvmCore",
                    "candidate_fields": ["HOST_BACKREF_OFFSET", "ABC_ENV_OFFSET", "ACTIVE_POOL_OFFSET"],
                    "pin_required": ["HOST_BACKREF_OFFSET (0 unless pinned)"],
                    "validation": "vtable validation + host cross-check",
                    "fallback": "strategy B (Entity -> Game) does not need it",
                },
                {
                    "name": "PlayerToplevel",
                    "candidate_fields": ["AVMCORE_BACKREF_OFFSET", "CLASS_ARRAY_OFFSET", "POOL_OBJECT_OFFSET"],
                    "pin_required": ["AVMCORE_BACKREF_OFFSET (0 unless pinned)"],
                    "validation": "AvmCore back-reference cycle",
                    "fallback": "skip to strategy B",
                },
                {
                    "name": "ScriptPlayer",
                    "candidate_fields": ["ACTIVE_TOPLEVEL_OFFSET", "ACTIVE_POOL_CACHE_OFFSET", "SWF_PLAYER_OFFSET"],
                    "pin_required": ["all three (0 unless pinned)"],
                    "validation": "toplevel/pool relationship",
                    "fallback": "not required for strategy B",
                },
                {
                    "name": "Domain / DomainEnv / Traits / TraitsBindings / ClassClosure / ScriptObject / PoolObject / AbcEnv / Namespace / Multiname",
                    "candidate_fields": ["PRIMARY_DOMAIN_OFFSET", "SECONDARY_DOMAIN_OFFSET", "SUPER_TRAITS_OFFSET", "CLASS_CLOSURE_OFFSET", "SLOT_ARRAY_OFFSET", "COMBINED_SLOT_INDEX_OFFSET", "CACHE_SLOT_OFFSET", "VTABLE_OFFSET", "GAMESESSION_OFFSET", "SIZE_OFFSET", "COUNT_OFFSET"],
                    "pin_required": "every referenced offset must be pinned and profiled; PIN_REQUIRED zero placeholders are never valid runtime offsets",
                    "validation": "each structure used must list pinned fields, candidate fields, independent validation, and a fallback",
                    "fallback": "if the current source data lacks enough pinned fields, choose the narrower Phase 3B milestone",
                },
            ],
            "conclusion": "The catalog contains 374 PIN_REQUIRED / zero-valued anchors and only 46 pinned references: the runtime walker is NOT yet reliable; Phase 3B must start with the narrow AIR-anchor milestone, not the walker.",
        },
        "exit_codes": EXIT_CODES,
    }


def write_json(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with io.open(path, "w", encoding="utf-8") as f:
        json.dump(obj, f, indent=2, ensure_ascii=False)
        f.write("\n")
    print("wrote", path)


def main():
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(SCHEMAS, exist_ok=True)
    os.makedirs(EXAMPLES, exist_ok=True)

    # ── CLI contract ──────────────────────────────────────────────────────────
    contract = {
        "schema_version": "1",
        "intent": "Phase 3B read-only live commands. All commands are read-only; none may silently fall back to stale constants. Exit codes are stable and distinct.",
        "exit_codes": EXIT_CODES,
        "commands": cli_commands(),
    }
    write_json(os.path.join(OUT, "phase3b_cli_contract.json"), contract)

    cli_schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "phase3b_cli_contract",
        "type": "object",
        "required": ["schema_version", "intent", "exit_codes", "commands"],
        "additionalProperties": False,
        "properties": {
            "schema_version": {"type": "string", "const": "1"},
            "intent": {"type": "string"},
            "exit_codes": {
                "type": "object",
                "patternProperties": {"^[0-9]+$": {"type": "string"}},
                "additionalProperties": False,
            },
            "commands": {
                "type": "array",
                "minItems": 9,
                "items": {
                    "type": "object",
                    "required": [
                        "name", "purpose", "required_process_state", "inputs",
                        "read_only_apis", "outputs", "exit_codes", "timeout_seconds",
                        "max_bytes_read", "validation_gates", "behavior_when_not_running",
                        "behavior_when_no_active_match", "behavior_on_stale_pointer",
                        "behavior_on_build_mismatch",
                    ],
                    "additionalProperties": False,
                    "properties": {
                        "name": {"type": "string", "minLength": 1},
                        "purpose": {"type": "string"},
                        "required_process_state": {"type": "array", "items": {"type": "string"}},
                        "inputs": {"type": "array", "items": {"type": "string"}},
                        "read_only_apis": {"type": "array", "items": {"type": "string"}},
                        "outputs": {"type": "array", "items": {"type": "string"}},
                        "exit_codes": {"type": "array", "items": {"type": "integer", "minimum": 0}},
                        "timeout_seconds": {"type": "integer", "minimum": 1},
                        "max_bytes_read": {"type": "integer", "minimum": 0},
                        "validation_gates": {"type": "array", "items": {"type": "string"}},
                        "behavior_when_not_running": {"type": "string"},
                        "behavior_when_no_active_match": {"type": "string"},
                        "behavior_on_stale_pointer": {"type": "string"},
                        "behavior_on_build_mismatch": {"type": "string"},
                    },
                },
            },
        },
    }
    write_json(os.path.join(SCHEMAS, "phase3b_cli_contract.schema.json"), cli_schema)

    # ── Validation plan ───────────────────────────────────────────────────────
    plan = validation_plan()
    write_json(os.path.join(OUT, "phase3b_validation_plan.json"), plan)

    # ── Design schemas ────────────────────────────────────────────────────────
    sources_enum = [
        "static_as3", "direct_abc", "historical_tamarin", "stable_user_reference",
        "message_reference", "runtime_read", "cross_object_relationship", "temporal_observation",
    ]
    check = {
        "type": "object",
        "required": ["check", "result", "evidence"],
        "additionalProperties": False,
        "properties": {
            "check": {"type": "string", "minLength": 1},
            "result": {"type": "string", "enum": ["pass", "fail", "unknown"]},
            "evidence": {"type": "string"},
        },
    }
    epoch_obj = {
        "type": "object",
        "required": ["process_epoch", "module_epoch", "match_epoch", "snapshot_sequence"],
        "additionalProperties": False,
        "properties": {
            "process_epoch": {"type": "integer", "minimum": 0},
            "module_epoch": {"type": "integer", "minimum": 0},
            "match_epoch": {"type": "integer", "minimum": 0},
            "snapshot_sequence": {"type": "integer", "minimum": 0},
        },
    }
    candidate_schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "runtime_candidate",
        "type": "object",
        "required": ["name", "address", "category", "sources", "status", "confidence", "checks", "epoch", "notes"],
        "additionalProperties": False,
        "properties": {
            "name": {"type": "string", "minLength": 1},
            "address": {"type": "string", "pattern": "^0x[0-9A-Fa-f]+$"},
            "category": {"type": "string", "minLength": 1},
            "sources": {"type": "array", "items": {"type": "string", "enum": sources_enum}},
            "status": {"type": "string", "enum": [
                "confirmed_for_snapshot", "high_confidence", "candidate", "stale", "rejected", "unreadable",
            ]},
            "confidence": {"type": "string", "enum": ["high", "medium", "low"]},
            "checks": {"type": "array", "items": check},
            "epoch": epoch_obj,
            "notes": {"type": "array", "items": {"type": "string"}},
        },
    }
    write_json(os.path.join(SCHEMAS, "runtime_candidate.schema.json"), candidate_schema)

    runtime_validation_schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "runtime_validation",
        "type": "object",
        "required": ["schema_version", "candidate", "verdict", "epoch", "warnings"],
        "additionalProperties": False,
        "properties": {
            "schema_version": {"type": "string", "const": "1"},
            "candidate": {"$ref": "#/definitions/candidate"},
            "verdict": {"type": "string", "enum": ["accepted", "rejected", "requires_retry"]},
            "epoch": epoch_obj,
            "warnings": {"type": "array", "items": {"type": "string"}},
        },
        "definitions": {"candidate": candidate_schema},
    }
    write_json(os.path.join(SCHEMAS, "runtime_validation.schema.json"), runtime_validation_schema)

    snapshot_schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "readonly_snapshot",
        "type": "object",
        "required": ["schema_version", "epoch", "status", "fingerprint", "game", "roster", "local_player", "camera", "stable_references", "warnings"],
        "additionalProperties": False,
        "properties": {
            "schema_version": {"type": "string", "const": "1"},
            "epoch": epoch_obj,
            "status": {"type": "string", "enum": ["coherent", "torn", "stale"]},
            "fingerprint": {"type": "object"},
            "game": {"type": "object"},
            "roster": {"type": "array", "items": {"type": "object"}},
            "local_player": {"type": "object"},
            "camera": {"type": "object"},
            "stable_references": {"type": "array", "items": {"type": "object"}},
            "warnings": {"type": "array", "items": {"type": "string"}},
        },
    }
    write_json(os.path.join(SCHEMAS, "readonly_snapshot.schema.json"), snapshot_schema)

    fingerprint_schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "runtime_fingerprint",
        "type": "object",
        "required": ["schema_version", "captured_at_utc", "process", "air", "other_modules", "anchor_profile", "anchor_profile_status"],
        "additionalProperties": False,
        "properties": {
            "schema_version": {"type": "string", "const": "1"},
            "captured_at_utc": {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$"},
            "process": {
                "type": "object",
                "required": ["pid", "start_time", "architecture", "executable_path", "exe_sha256", "pe_timestamp", "size_of_image", "file_version"],
                "additionalProperties": False,
                "properties": {
                    "pid": {"type": "integer", "minimum": 0},
                    "start_time": {"type": "string"},
                    "architecture": {"type": "string", "enum": ["x86_64", "x86"]},
                    "executable_path": {"type": "string"},
                    "exe_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$"},
                    "pe_timestamp": {"type": "integer", "minimum": 0},
                    "size_of_image": {"type": "integer", "minimum": 0},
                    "file_version": {"type": "string"},
                },
            },
            "air": {
                "type": "object",
                "required": ["module_name", "module_path", "module_base", "module_size", "sha256", "pe_timestamp", "file_version"],
                "additionalProperties": False,
                "properties": {
                    "module_name": {"type": "string"},
                    "module_path": {"type": "string"},
                    "module_base": {"type": "string", "pattern": "^0x[0-9A-Fa-f]+$"},
                    "module_size": {"type": "integer", "minimum": 0},
                    "sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$"},
                    "pe_timestamp": {"type": "integer", "minimum": 0},
                    "file_version": {"type": "string"},
                },
            },
            "other_modules": {
                "type": "array",
                "items": {
                    "type": "object",
                    "required": ["name", "base", "size"],
                    "additionalProperties": False,
                    "properties": {
                        "name": {"type": "string"},
                        "base": {"type": "string", "pattern": "^0x[0-9A-Fa-f]+$"},
                        "size": {"type": "integer", "minimum": 0},
                    },
                },
            },
            "anchor_profile": {"type": "string", "minLength": 1},
            "anchor_profile_status": {"type": "string", "enum": [
                "exact_known_build", "compatible_candidate", "unknown_build", "mismatched_build",
            ]},
        },
    }
    write_json(os.path.join(SCHEMAS, "runtime_fingerprint.schema.json"), fingerprint_schema)

    # ── Deterministic example instances (validated by tests) ─────────────────
    fp_example = {
        "schema_version": "1",
        "captured_at_utc": "2026-08-06T00:00:00Z",
        "process": {
            "pid": 4242,
            "start_time": "2026-08-06T00:00:00Z",
            "architecture": "x86_64",
            "executable_path": "C:/games/Brawlhalla/Brawlhalla.exe",
            "exe_sha256": "aa" * 32,
            "pe_timestamp": 0,
            "size_of_image": 0x100000,
            "file_version": "1.0.0.0",
        },
        "air": {
            "module_name": "Adobe AIR.dll",
            "module_path": "C:/games/Brawlhalla/Adobe AIR.dll",
            "module_base": "0x7FF600000000",
            "module_size": 0x2000000,
            "sha256": "bb" * 32,
            "pe_timestamp": 0,
            "file_version": "32.0.0.0",
        },
        "other_modules": [
            {"name": "Brawlhalla.exe", "base": "0x7FF640000000", "size": 0x100000}
        ],
        "anchor_profile": "bh-32.0.0.0",
        "anchor_profile_status": "unknown_build",
    }
    write_json(os.path.join(EXAMPLES, "runtime_fingerprint.example.json"), fp_example)

    cand_example = {
        "name": "Entity",
        "address": "0x7FF600030000",
        "category": "entity_candidate",
        "sources": ["static_as3", "direct_abc", "runtime_read", "cross_object_relationship"],
        "status": "confirmed_for_snapshot",
        "confidence": "high",
        "checks": [
            {"check": "object_span_readable", "result": "pass", "evidence": "0x7ff600030000..0x7ff600030640 readable"},
            {"check": "vtable_plausible", "result": "pass", "evidence": "0x7ff640001000 into executable region"},
            {"check": "game_relation_consistent", "result": "pass", "evidence": "0x7ff600010000 == expected 0x7ff600010000"},
            {"check": "damage_finite_double", "result": "pass", "evidence": "0 at 0x7ff6000305d8"},
            {"check": "appears_in_roster", "result": "pass", "evidence": "among 2 element(s)"},
        ],
        "epoch": {"process_epoch": 0, "module_epoch": 0, "match_epoch": 0, "snapshot_sequence": 1},
        "notes": [],
    }
    write_json(os.path.join(EXAMPLES, "runtime_candidate.example.json"), cand_example)

    val_example = {
        "schema_version": "1",
        "candidate": cand_example,
        "verdict": "accepted",
        "epoch": {"process_epoch": 0, "module_epoch": 0, "match_epoch": 0, "snapshot_sequence": 1},
        "warnings": [],
    }
    write_json(os.path.join(EXAMPLES, "runtime_validation.example.json"), val_example)

    snap_example = {
        "schema_version": "1",
        "epoch": {"process_epoch": 0, "module_epoch": 0, "match_epoch": 0, "snapshot_sequence": 2},
        "status": "coherent",
        "fingerprint": fp_example,
        "game": {"qname": "GameType", "address": "0x7FF600010000", "status": "game_validated"},
        "roster": [cand_example],
        "local_player": cand_example,
        "camera": {"qname": "CameraController", "status": "candidate"},
        "stable_references": [
            {"offset": "0x5D8", "field": "damage", "status": "pending_experiments"}
        ],
        "warnings": [],
    }
    write_json(os.path.join(EXAMPLES, "readonly_snapshot.example.json"), snap_example)

    print("design artifacts written")


if __name__ == "__main__":
    main()
