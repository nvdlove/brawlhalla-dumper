"""Package the current read-only build without carrying old runtime evidence."""
from pathlib import Path
import argparse
import hashlib
import json
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
ABC = "7d308423eaebcc82dfdda4ecc0e57d3abe78569534023aa7f9d776f626356db9"
AIR = "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--analysis", type=Path, required=True)
parser.add_argument("--profile", type=Path, required=True)
parser.add_argument("--binary", type=Path, required=True)
parser.add_argument("--audit", type=Path)
parser.add_argument("--anchors", type=Path, default=ROOT / "output/runtime_structure_anchor_subset.json")
parser.add_argument("--out", type=Path, required=True)
args = parser.parse_args()
analysis = json.loads(args.analysis.read_text(encoding="utf-8-sig"))
profile = json.loads(args.profile.read_text(encoding="utf-8-sig"))
if analysis["input_sha256"] != ABC or profile["build"]["gameplay_abc_sha256"] != ABC:
    raise ValueError("exact gameplay build does not match")
if not args.anchors.is_file():
    raise ValueError("missing native runtime anchor subset required by the live class walk")
if args.out.exists():
    raise ValueError("output exists; choose a new directory to preserve prior artifacts")
for directory in ("bin", "catalogs", "ct", "docs", "offsets", "output", "profiles", "runtime", "schemas"):
    (args.out / directory).mkdir(parents=True, exist_ok=True)
binary = args.out / "bin/brawlhalla-dumper.exe"
shutil.copy2(args.binary, binary)
shutil.copy2(ROOT / "scripts/Refresh-ReadOnly-CT.ps1", args.out / "Refresh-ReadOnly-CT.ps1")
shutil.copytree(ROOT / "schemas", args.out / "schemas", dirs_exist_ok=True)
shutil.copy2(args.analysis, args.out / "catalogs/abc_layouts.json")
shutil.copy2(args.profile, args.out / "profiles/entity_layout_profile.json")
shutil.copy2(args.anchors, args.out / "output/runtime_structure_anchor_subset.json")
shutil.copy2(ROOT / "docs/OFFSET_UPDATE_25942757.md", args.out / "docs/OFFSET_UPDATE_25942757.md")
if args.audit:
    shutil.copy2(args.audit, args.out / "profiles/source_offset_audit.json")
template_path = args.out / "profiles/readonly_recipe_template.json"
shutil.copy2(ROOT / "tests/fixtures/readonly_recipe_template.json", template_path)
for extension in ("md", "txt"):
    subprocess.run([str(binary.resolve()), "dump-offsets", "--manifest", str(template_path.resolve()), "--for-gameplay-abc-sha256", ABC, "--out", str((args.out / f"offsets/OFFSETS.{extension}").resolve())], cwd=args.out, check=True)

classes = []
markdown = ["# All current ABC class-field offsets", "", f"Gameplay ABC SHA-256: `{ABC}`", "", "Static parser output. Inherited-layout uncertainty is preserved per class; this is not live certification.", ""]
rows = []
for cls in analysis["classes"]:
    fields = [{key: field[key] for key in ("name", "declared_type", "byte_offset", "byte_offset_hex", "pool_kind", "trait_kind")} for field in cls["fields"]]
    classes.append({"qname": cls["qname"], "class_index": cls["class_index"], "instance_size": cls["instance_size"], "size_confidence": cls["size_confidence"], "warnings": cls["warnings"], "fields": fields})
    markdown += [f"## {cls['qname']}", "", f"Size `{cls['instance_size_hex']}`; confidence `{cls['size_confidence']}`.", "", "| Offset | Field | Type | Pool |", "|---|---|---|---|"]
    for field in sorted(fields, key=lambda f: f["byte_offset"]):
        values = [field["byte_offset_hex"], field["name"], field["declared_type"], field["pool_kind"]]
        markdown.append("| " + " | ".join(str(value).replace("|", "\\|") for value in values) + " |")
        rows.append("\t".join([cls["qname"]] + values))
    markdown.append("")
all_fields = {"gameplay_abc_sha256": ABC, "read_only": True, "epoch_local_addresses_included": False, "live_validated_this_session": False, "class_count": len(classes), "field_count": len(rows), "classes": classes}
(args.out / "offsets/ALL_CLASS_FIELDS.json").write_text(json.dumps(all_fields, indent=2), encoding="utf-8")
(args.out / "offsets/ALL_CLASS_FIELDS.md").write_text("\n".join(markdown), encoding="utf-8")
(args.out / "offsets/ALL_CLASS_FIELDS.txt").write_text("Class\tOffset\tField\tType\tPool\n" + "\n".join(rows) + "\n", encoding="utf-8")
(args.out / "OPEN_READONLY_CT.cmd").write_text('@echo off\r\ncd /d "%~dp0"\r\npowershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Refresh-ReadOnly-CT.ps1"\r\nif errorlevel 1 pause\r\n', encoding="ascii")
readme = f"""# Brawlhalla read-only offset update - build 25942757

Gameplay ABC: `{ABC}`
Adobe AIR: `{AIR}`

The installed SWF and AIR file hashes were checked in the update session. The
current ABC contains {len(classes)} classes and {len(rows)} field-layout records.
`offsets/OFFSETS.md` and `.txt` contain 112 named semantic recipes generated from
the exact current profile. `ALL_CLASS_FIELDS.*` contains the full static layout
export, including confidence and unresolved-layout warnings in JSON.

Enter Training Room, then run `OPEN_READONLY_CT.cmd`. It performs the full nine-step
live rebind using current gameplay pool 668, and generates the CT only after the
snapshot and manifest gates pass. Re-run after restarting or moving the folder.
For a check without opening Cheat Engine, run `Refresh-ReadOnly-CT.ps1 -NoOpen`.

Live acceptance is PENDING until this generated package completes its first
nine-step rebind. No old CT, runtime manifest, process pointers, or historical
semantic catalogs are included as current outputs. The `ct` directory is populated
by the first successful rebind.

Read-only changes cover Entity fields and roots, GameType settings and clocks,
ItemType ItemID, exact class pins, generated recipes and CT, and old-build regression
support. Unknown gameplay hashes continue to fail closed.
"""
(args.out / "README_FIRST.md").write_text(readme, encoding="utf-8")
manifest = {"buildid": "25942757", "gameplay_abc_sha256": ABC, "air_sha256": AIR, "class_count": len(classes), "field_count": len(rows), "named_semantic_symbols": 112, "access_mode": "read_only", "live_acceptance": "pending_first_rebind", "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest()}
(args.out / "docs/RELEASE_STATUS.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
hashes = []
for path in sorted(args.out.rglob("*")):
    if path.is_file():
        hashes.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.relative_to(args.out).as_posix()}")
(args.out / "SHA256SUMS.txt").write_text("\n".join(hashes) + "\n", encoding="utf-8")
print(json.dumps(manifest))
