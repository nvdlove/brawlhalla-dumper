"""Verify and optionally seal the installed build 25942757 offset update."""
from pathlib import Path
import argparse
import ctypes
import hashlib
import json
import re
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--stage", type=Path, required=True, help="Preserved source/build staging directory")
parser.add_argument("--backup", type=Path, required=True, help="Backup produced by the guarded installer")
parser.add_argument("--seal", action="store_true", help="Write the installation report and refresh package hashes")
args = parser.parse_args()
release = root / "dist/brawlhalla-offline-readonly-build-25942757-updated"
runtime = release / "runtime/rebind"
evidence = root / "evidence/offset_update_25942757_20261020"
abc_hash = "7d308423eaebcc82dfdda4ecc0e57d3abe78569534023aa7f9d776f626356db9"
binary_hash = "ba6f0d13c1fe86c631ecf9eca027f80c41b0b1cce872888edf4668328b278855"

def read_json(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

stage_files = {p.relative_to(args.stage).as_posix(): sha(p) for p in (args.stage / "src").rglob("*.rs")}
installed_files = {p.relative_to(root).as_posix(): sha(p) for p in (root / "src").rglob("*.rs")}
assert stage_files == installed_files, "Installed Rust source differs from the verified release source"
for name in ("Cargo.toml", "Cargo.lock", "tests/schema_validation.rs"):
    assert sha(root / name) == sha(args.stage / name), name
    installed_files[name] = sha(root / name)
for path in (root / "schemas").glob("*.json"):
    assert sha(path) == sha(args.stage / path.relative_to(root)), path.name
    assert sha(path) == sha(release / "schemas" / path.name), path.name
    installed_files[path.relative_to(root).as_posix()] = sha(path)
source_digest = hashlib.sha256(json.dumps(installed_files, sort_keys=True).encode()).hexdigest()
assert sha(release / "bin/brawlhalla-dumper.exe") == binary_hash
records = read_json(args.backup / "source-manifest.json")
for record in records:
    if record["before_sha256"] is not None:
        assert sha(args.backup / record["path"]) == record["before_sha256"], record["path"]
assert (args.backup / "README.md").is_file()

test_bytes = (evidence / "installed-source-tests.log").read_bytes()
test_log = test_bytes.decode("utf-16" if test_bytes.startswith(b"\xff\xfe") else "utf-8-sig")
assert "test result: ok. 411 passed; 0 failed" in test_log
assert "test result: ok. 168 passed; 0 failed" in test_log

run = read_json(runtime / "rebind_run.json")
expected = ["fingerprint", "walk-runtime-classes", "dump-pool-abc", "analyze-abc", "bridge-runtime-semantics", "probe-instances", "probe-gameplay-snapshot", "generate-ce-manifest", "generate-ce-table"]
assert run["status"] == "pass" and [s["name"] for s in run["steps"]] == expected
assert all(step["exit_code"] == 0 for step in run["steps"])
assert all(Path(path).resolve().is_relative_to(runtime.resolve()) for path in run["artifacts"].values())
manifest = read_json(runtime / "manifest.json")
assert manifest["gameplay_abc_sha256"] == abc_hash and manifest["entity_layout_profile"] == "build_25942757"
assert manifest["access_mode"] == "read_only" and len(manifest["symbols"]) == 112
assert manifest["root_recovery"]["roster_offset"] == "0x598"
assert manifest["root_recovery"]["local_entity_offset"] == "0x620"
symbols = {symbol["id"]: symbol for symbol in manifest["symbols"]}
assert symbols["local.item_id"]["steps"][3]["value"] == "0xDC"
assert symbols["match.configured_starting_lives"]["steps"][0]["value"] == "0x558:_-I3W"
analysis = read_json(runtime / "abc_analysis.json")
export = read_json(release / "offsets/ALL_CLASS_FIELDS.json")
assert analysis["input_sha256"] == export["gameplay_abc_sha256"] == abc_hash
classes = {c["qname"]: c for c in analysis["classes"]}
assert len(classes) == len(export["classes"]) == export["class_count"] == 854
field_count = 0
keys = ("name", "declared_type", "byte_offset", "byte_offset_hex", "pool_kind", "trait_kind")
for cls in export["classes"]:
    fresh = classes[cls["qname"]]
    assert cls["fields"] == [{key: f[key] for key in keys} for f in fresh["fields"]], cls["qname"]
    assert cls["size_confidence"] == fresh["size_confidence"]
    field_count += len(cls["fields"])
assert field_count == export["field_count"] == 11144

failures = []
def inspect(value):
    if isinstance(value, dict):
        if value.get("passed") is False: failures.append(value)
        for child in value.values(): inspect(child)
    elif isinstance(value, list):
        for child in value: inspect(child)
soak = read_json(evidence / "installed-live-soak.json")
phases = ("phase3e_status", "phase3f_status", "phase4a_status", "phase4e_status", "phase4f_status", "phase4i_status", "phase4j_status", "phase4o_status", "phase4p_status")
for captured in soak["samples"]:
    sample = captured["snapshot"]
    assert all(sample[phase].startswith("validated_") for phase in phases)
    assert sample["match_life_settings"]["scoring_name"] == "TRAINING"
    inspect(sample)
assert len(soak["samples"]) == 25 and not failures

table = release / "ct/Brawlhalla_ReadOnly_SelfHealing.CT"
assert table.read_bytes() == (runtime / "table.ct").read_bytes()
tree = ET.parse(table).getroot()
assert not tree.findall(".//CheatEntry")
lua = tree.find("LuaScript").text
assert str(release / "bin/brawlhalla-dumper.exe").replace("\\", "\\\\") in lua
assert "brawlhalla-offset-update-20261020" not in lua, "Stale staging paths in installed CT"
for name in ("writeInteger", "writeFloat", "writeDouble", "writeBytes", "autoAssemble"):
    assert not re.search(r"\b" + name + r"\s*\(", lua, flags=re.IGNORECASE), name
payload = lua.encode("utf-8")
library = ctypes.CDLL(r"C:\Program Files\Cheat Engine\lua53-64.dll")
library.luaL_newstate.restype = ctypes.c_void_p
library.luaL_loadbufferx.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_size_t, ctypes.c_char_p, ctypes.c_char_p]
library.lua_tolstring.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.POINTER(ctypes.c_size_t)]
library.lua_tolstring.restype = ctypes.c_char_p
library.lua_close.argtypes = [ctypes.c_void_p]
state = library.luaL_newstate()
assert state
try:
    result = library.luaL_loadbufferx(state, payload, len(payload), b"installed_readonly_table", b"t")
    assert result == 0, library.lua_tolstring(state, -1, None)
finally:
    library.lua_close(state)

report = {
    "status": "pass", "buildid": "25942757", "installed_repository": str(root), "installed_release": str(release),
    "backup": str(args.backup), "source_preconditions_applied": len(records), "source_sha256": source_digest,
    "binary_sha256": binary_hash, "rust_tests_passed": 411, "schema_tests_passed": 168, "total_tests_passed": 579,
    "live_rebind_steps_passed": 9, "live_soak_samples": 25, "live_soak_failed_checks": 0,
    "classes": 854, "field_records_equal_fresh_live_abc_analysis": field_count, "semantic_recipes": 112,
    "installed_ct_paths": "pass", "lua_syntax": "pass", "table_sha256": sha(table),
    "ce_gui_runtime_verified": False, "active_power_nonnull_capture": False,
    "ce_test_process_cleanup": "owned_pid_12728_closed_after_identity_check", "original_repository_modified": True,
    "remaining_required_work": [], "strict_clippy": "four_preexisting_findings_in_unchanged_files",
}
if args.seal:
    (evidence / "INSTALLATION_VERIFICATION.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    (release / "docs/RELEASE_STATUS.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    hashes = [f"{sha(path)}  {path.relative_to(release).as_posix()}" for path in sorted(release.rglob("*")) if path.is_file() and path.name != "SHA256SUMS.txt"]
    (release / "SHA256SUMS.txt").write_text("\n".join(hashes) + "\n", encoding="utf-8")
for line in (release / "SHA256SUMS.txt").read_text().splitlines():
    expected_hash, relative = line.split("  ", 1)
    assert sha(release / relative) == expected_hash, relative
print(json.dumps(report))
