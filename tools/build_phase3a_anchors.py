#!/usr/bin/env python3
"""Phase 3A: scoped runtime anchor catalog.

Parses `stratum-main/generated/dumper/tamarin_structs.rs` and rebuilds every
constant with its real Rust module scope so duplicate unqualified names remain
distinguishable. Deterministic output (no timestamps).

Outputs:
  output/runtime_anchor_catalog.json
  schemas/runtime_anchor_catalog.schema.json
"""
import hashlib
import io
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SOURCE = os.path.join(ROOT, "..", "stratum-main", "generated", "dumper", "tamarin_structs.rs")
# Real wiring scope derived from stratum-main/src/bin/*.rs references.
SCOPE_ROOT = "stratum::bot::dumper::tamarin_structs"

MOD_RE = re.compile(r"^\s*pub\s+mod\s+(\w+)\s*\{")
CONST_RE = re.compile(r"^\s*pub\s+const\s+(\w+)\s*:\s*([^=]+?)\s*=\s*([^;]+);")
DATE_RE = re.compile(r"\b(19|20)\d{2}[-/]\d{1,2}[-/]\d{1,2}\b|\bAIR\.dll\b|\bwiki\b|\bversion\b|\bv\d+\b", re.I)


def parse_source(path):
    with io.open(path, "r", encoding="utf-8", errors="replace") as f:
        lines = f.readlines()
    stack = []
    records = []
    pending_comments = []
    for lineno, raw in enumerate(lines, start=1):
        line = raw.rstrip("\n")
        stripped = line.strip()
        if stripped.startswith("//"):
            pending_comments.append(stripped[2:].strip())
            continue
        m = MOD_RE.match(line)
        if m:
            stack.append(m.group(1))
            pending_comments.clear()
            continue
        if stripped == "}" and stack:
            stack.pop()
            pending_comments.clear()
            continue
        m = CONST_RE.match(line)
        if m:
            name, ty, expr = m.group(1), m.group(2).strip(), m.group(3).strip()
            records.append(
                {
                    "symbol": name,
                    "type": ty,
                    "expr": expr,
                    "line": lineno,
                    "module": list(stack),
                    "comments": pending_comments[-6:],
                }
            )
            pending_comments.clear()
    return records


def parse_value(expr):
    expr = expr.strip()
    m = re.fullmatch(r"0[xX]([0-9a-fA-F]+)", expr)
    if m:
        return int(m.group(1), 16)
    m = re.fullmatch(r"(\d+)", expr)
    if m:
        return int(m.group(1))
    if "MAX" in expr.upper():
        return 0
    return None  # non-numeric (string/other)


def categorize(name):
    up = name.upper()
    if "VTABLE" in up:
        return "vtable_rva"
    if "SLOT" in up:
        return "slot_rva"
    if up.endswith("_RVA"):
        return "module_rva"
    if "OFFSET" in up:
        return "field_offset"
    if "SIZE" in up:
        return "size"
    if "HASH" in up:
        return "build_identity"
    return "constant"


def derive_status(name, value, comments):
    blob = " ".join(comments).lower()
    if "pin_required" in blob:
        return "pin_required"
    if "hand-pinned" in blob or "hand pinned" in blob or "ce-verified" in blob or "verified" in blob:
        return "pinned_reference"
    if "candidate" in blob or "tentative" in blob or "unverified" in blob or "historical" in blob:
        return "candidate"
    if value is None or value == 0:
        return "pin_required"
    return "reference_only"


def derive_requirements(category, comments):
    req = []
    blob = " ".join(comments).lower()
    for kw in ["must", "require", "validate", "verify", "check", "confirm"]:
        if kw in blob:
            req.append(blob)
            break
    if category == "slot_rva":
        req.extend(
            [
                "RVA within module bounds",
                "target page readable",
                "pointer canonicality",
                "independent cross-check",
            ]
        )
    elif category == "vtable_rva":
        req.extend(
            [
                "RVA within module bounds",
                "first vtable entries point into executable module regions",
                "historical vtable RVA is supporting evidence only",
            ]
        )
    elif category == "field_offset":
        req.extend(["object span readable", "object relationship validation"])
    return list(dict.fromkeys(req))


def derive_build_scope(comments):
    hits = [DATE_RE.search(c).group(0) for c in comments if DATE_RE.search(c)]
    return " | ".join(dict.fromkeys(hits))


def main():
    records = parse_source(SOURCE)
    anchors = []
    for r in records:
        module_path = "::".join([SCOPE_ROOT] + r["module"])
        qualified = f"{module_path}::{r['symbol']}"
        value = parse_value(r["expr"])
        category = categorize(r["symbol"])
        status = derive_status(r["symbol"], value, r["comments"])
        anchors.append(
            {
                "qualified_symbol": qualified,
                "module_path": module_path,
                "symbol": r["symbol"],
                "value": value if value is not None else 0,
                "hex": f"0x{value:X}" if value is not None else "0x0",
                "category": category,
                "source_line": r["line"],
                "comment": " ".join(r["comments"]),
                "status": status,
                "build_scope": derive_build_scope(r["comments"]),
                "validation_requirements": derive_requirements(category, r["comments"]),
                "conflicts": [],
            }
        )
    anchors.sort(key=lambda a: a["qualified_symbol"])

    # Conflicts: duplicate unqualified names.
    by_name = {}
    for a in anchors:
        by_name.setdefault(a["symbol"], []).append(a["qualified_symbol"])
    dupes = {k: v for k, v in by_name.items() if len(v) > 1}
    for a in anchors:
        if a["symbol"] in dupes:
            a["conflicts"] = [q for q in dupes[a["symbol"]] if q != a["qualified_symbol"]]

    summary = {
        "total": len(anchors),
        "module_rvas": sum(1 for a in anchors if a["category"] == "module_rva"),
        "slot_rvas": sum(1 for a in anchors if a["category"] == "slot_rva"),
        "vtable_rvas": sum(1 for a in anchors if a["category"] == "vtable_rva"),
        "field_offsets": sum(1 for a in anchors if a["category"] == "field_offset"),
        "sizes": sum(1 for a in anchors if a["category"] == "size"),
        "build_identity": sum(1 for a in anchors if a["category"] == "build_identity"),
        "constants": sum(1 for a in anchors if a["category"] == "constant"),
        "pin_required": sum(1 for a in anchors if a["status"] == "pin_required"),
        "pinned_reference": sum(1 for a in anchors if a["status"] == "pinned_reference"),
        "candidate": sum(1 for a in anchors if a["status"] == "candidate"),
        "reference_only": sum(1 for a in anchors if a["status"] == "reference_only"),
        "duplicate_unqualified_names": sorted(dupes.keys()),
    }

    with io.open(SOURCE, "rb") as f:
        src_sha = hashlib.sha256(f.read()).hexdigest()

    catalog = {
        "schema_version": "1",
        "source": "stratum-main/generated/dumper/tamarin_structs.rs",
        "source_sha256": src_sha,
        "module_scope_root": SCOPE_ROOT,
        "anchors": anchors,
        "summary": summary,
        "warnings": [],
    }

    out_dir = os.path.join(ROOT, "output")
    schema_dir = os.path.join(ROOT, "schemas")
    os.makedirs(out_dir, exist_ok=True)
    os.makedirs(schema_dir, exist_ok=True)
    with io.open(os.path.join(out_dir, "runtime_anchor_catalog.json"), "w", encoding="utf-8") as f:
        json.dump(catalog, f, indent=2, ensure_ascii=False)
        f.write("\n")

    schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "runtime_anchor_catalog",
        "type": "object",
        "required": ["schema_version", "source", "source_sha256", "module_scope_root", "anchors", "summary", "warnings"],
        "additionalProperties": False,
        "properties": {
            "schema_version": {"type": "string", "const": "1"},
            "source": {"type": "string"},
            "source_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$"},
            "module_scope_root": {"type": "string", "minLength": 1},
            "anchors": {
                "type": "array",
                "minItems": 1,
                "items": {
                    "type": "object",
                    "required": [
                        "qualified_symbol", "module_path", "symbol", "value", "hex",
                        "category", "source_line", "comment", "status", "build_scope",
                        "validation_requirements", "conflicts",
                    ],
                    "additionalProperties": False,
                    "properties": {
                        "qualified_symbol": {"type": "string", "minLength": 1},
                        "module_path": {"type": "string", "minLength": 1},
                        "symbol": {"type": "string", "minLength": 1},
                        "value": {"type": "integer", "minimum": 0},
                        "hex": {"type": "string", "pattern": "^0x[0-9A-Fa-f]+$"},
                        "category": {"type": "string", "enum": [
                            "module_rva", "slot_rva", "vtable_rva", "field_offset",
                            "size", "build_identity", "constant",
                        ]},
                        "source_line": {"type": "integer", "minimum": 1},
                        "comment": {"type": "string"},
                        "status": {"type": "string", "enum": [
                            "reference_only", "candidate", "pinned_reference",
                            "pin_required", "rejected",
                        ]},
                        "build_scope": {"type": "string"},
                        "validation_requirements": {"type": "array", "items": {"type": "string"}},
                        "conflicts": {"type": "array", "items": {"type": "string"}},
                    },
                },
            },
            "summary": {
                "type": "object",
                "required": [
                    "total", "module_rvas", "slot_rvas", "vtable_rvas", "field_offsets",
                    "sizes", "build_identity", "constants", "pin_required",
                    "pinned_reference", "candidate", "reference_only",
                    "duplicate_unqualified_names",
                ],
                "additionalProperties": False,
                "properties": {
                    "total": {"type": "integer", "minimum": 0},
                    "module_rvas": {"type": "integer", "minimum": 0},
                    "slot_rvas": {"type": "integer", "minimum": 0},
                    "vtable_rvas": {"type": "integer", "minimum": 0},
                    "field_offsets": {"type": "integer", "minimum": 0},
                    "sizes": {"type": "integer", "minimum": 0},
                    "build_identity": {"type": "integer", "minimum": 0},
                    "constants": {"type": "integer", "minimum": 0},
                    "pin_required": {"type": "integer", "minimum": 0},
                    "pinned_reference": {"type": "integer", "minimum": 0},
                    "candidate": {"type": "integer", "minimum": 0},
                    "reference_only": {"type": "integer", "minimum": 0},
                    "duplicate_unqualified_names": {"type": "array", "items": {"type": "string"}},
                },
            },
            "warnings": {"type": "array", "items": {"type": "string"}},
        },
    }
    with io.open(os.path.join(schema_dir, "runtime_anchor_catalog.schema.json"), "w", encoding="utf-8") as f:
        json.dump(schema, f, indent=2)
        f.write("\n")

    print(f"catalog: {len(anchors)} anchors -> output/runtime_anchor_catalog.json")
    print("summary:", json.dumps(summary))
    print(f"duplicate unqualified names: {len(dupes)}")
    for name in sorted(dupes)[:12]:
        print(f"  {name}: {dupes[name]}")


if __name__ == "__main__":
    main()
