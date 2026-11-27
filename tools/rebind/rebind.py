"""Brawlhalla build rebind: gameplay ABC -> semantic offsets.

Two subcommands:
  extract  pull the uncrypted gameplay ABC out of BrawlhallaAir.swf
  emit     align a new build against the last known-good one and write a profile

The alignment is name-agnostic: BMG rotates `§_-XXXX§` identifiers and shuffles
field order inside each typed pool on every patch, but the decompiled source is
otherwise near-identical, so line alignment votes recover the rename map.
"""
from __future__ import annotations

import argparse
import collections
import difflib
import hashlib
import json
import os
import re
import struct
import sys
import zlib
from pathlib import Path

TOKEN = re.compile(r"Â?§(_-[A-Za-z0-9]+)§")
VARDECL = re.compile(
    r"^\s*public\s+(static\s+)?var\s+([^:;]+):\s*([A-Za-z0-9_.]+)\s*[;=]"
)
U32_TYPES = {"uint", "int", "Boolean"}

SWF_TAG_POOL_ABC = 72


# --------------------------------------------------------------------------- #
# extract
# --------------------------------------------------------------------------- #
def swf_body(raw: bytes) -> bytes:
    """Return the uncompressed SWF body (supports CWS/FWS)."""
    if raw[:3] == b"CWS":
        return raw[:8] + zlib.decompress(raw[8:])
    if raw[:3] == b"FWS":
        return raw
    raise SystemExit(f"not a SWF (signature {raw[:3]!r})")


def extract_abc(swf_path: Path) -> bytes:
    """Pull the gameplay ABC payload (custom tag 72) from BrawlhallaAir.swf."""
    body = swf_body(swf_path.read_bytes())

    pos = 8
    nbits = body[pos] >> 3
    pos += (5 + 4 * nbits + 7) // 8  # RECT
    pos += 4  # frame rate + frame count

    found = []
    while pos + 2 <= len(body):
        code_len = struct.unpack_from("<H", body, pos)[0]
        code = code_len >> 6
        length = code_len & 0x3F
        pos += 2
        if length == 0x3F:
            length = struct.unpack_from("<I", body, pos)[0]
            pos += 4
        if code == SWF_TAG_POOL_ABC:
            found.append(body[pos : pos + length])
        if code == 0:
            break
        pos += length

    if not found:
        raise SystemExit(f"no tag-{SWF_TAG_POOL_ABC} ABC payload in {swf_path}")
    if len(found) > 1:
        raise SystemExit(f"expected one ABC payload, found {len(found)}")
    return found[0]


# --------------------------------------------------------------------------- #
# source helpers
# --------------------------------------------------------------------------- #
def read_lines(path: Path) -> list[str]:
    return path.read_text(encoding="utf-8", errors="replace").splitlines()


def instance_fields(path: Path) -> list[tuple[str, str]]:
    out = []
    for line in read_lines(path):
        m = VARDECL.match(line)
        if m and not m.group(1):
            out.append((m.group(2).strip(), m.group(3)))
    return out


def find_source(as3_dir: Path, qname: str) -> Path | None:
    """Locate the .as file for a scrambled/real class qname like `_-T13`."""
    bare = qname.lstrip("_").lstrip("-")
    hits = sorted(as3_dir.rglob("*.as"))
    exact = [p for p in hits if TOKEN.search(p.name) and bare in p.name]
    if exact:
        return exact[0]
    return None


def find_entity_source(as3_dir: Path, reference: Path) -> Path:
    """Pick the class in `as3_dir` that best matches `reference` structurally."""
    ref_fields = instance_fields(reference)
    ref_hist = collections.Counter(t for _, t in ref_fields)
    target = len(ref_fields)

    best = None
    for p in as3_dir.rglob("*.as"):
        try:
            fields = instance_fields(p)
        except OSError:
            continue
        if abs(len(fields) - target) > 8:
            continue
        hist = collections.Counter(t for _, t in fields)
        distance = sum(abs(hist[k] - ref_hist[k]) for k in set(hist) | set(ref_hist))
        score = (distance, abs(len(fields) - target))
        if best is None or score < best[0]:
            best = (score, p)

    if best is None:
        raise SystemExit(f"could not locate an Entity-shaped class under {as3_dir}")
    score, path = best
    if score[0] != 0:
        print(
            f"warning: best Entity match {path.name} has type-histogram distance {score[0]}",
            file=sys.stderr,
        )
    return path


def align(src: Path, dst: Path) -> dict[str, dict]:
    """Line-align two decompiled classes and vote on renamed identifiers."""
    old, new = read_lines(src), read_lines(dst)
    nold = [TOKEN.sub("#", l).strip() for l in old]
    nnew = [TOKEN.sub("#", l).strip() for l in new]

    sm = difflib.SequenceMatcher(None, nold, nnew, autojunk=False)
    votes: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag != "equal":
            continue
        for a, b in zip(old[i1:i2], new[j1:j2]):
            ta, tb = TOKEN.findall(a), TOKEN.findall(b)
            if len(ta) != len(tb) or not ta:
                continue
            for x, y in zip(ta, tb):
                votes[x][y] += 1

    out = {}
    for o, c in votes.items():
        n, count = c.most_common(1)[0]
        total = sum(c.values())
        out[o] = {
            "new": n,
            "confidence": round(count / total, 4),
            "votes": f"{count}/{total}",
        }
    return out


# --------------------------------------------------------------------------- #
# emit
# --------------------------------------------------------------------------- #
def classify(declared_type: str) -> str:
    return "u32" if declared_type in U32_TYPES else ("double" if declared_type == "Number" else "atom")


VECTOR_PREFIX = "__AS3__.vec::Vector.<"


def norm_type(declared_type: str, class_names: set[str]) -> str:
    """Replace build-local class names with `#` so two builds stay comparable.

    Builtins (`uint`, `Array`, `String`, ...) and anything that is not a class in
    that build are kept verbatim, so a genuine type change still shows up.
    """
    if declared_type.startswith(VECTOR_PREFIX) and declared_type.endswith(">"):
        inner = declared_type[len(VECTOR_PREFIX) : -1]
        return f"{VECTOR_PREFIX}{norm_type(inner, class_names)}>"
    return "#" if declared_type in class_names else declared_type


def type_sequence(cls: dict, class_names: set[str]) -> list[tuple[str, str]]:
    """Ordered (pool_kind, normalized type) of slot traits — the layout fingerprint."""
    return [
        (f["pool_kind"], norm_type(f["declared_type"], class_names))
        for f in cls["fields"]
        if f["trait_kind"] == "slot"
    ]


def layout_unchanged(
    prev_cls: dict,
    cur_cls: dict,
    prev_classes: dict[str, dict],
    cur_classes: dict[str, dict],
) -> bool:
    """True when field order and type shapes are identical, so offsets carry."""
    return type_sequence(prev_cls, set(prev_classes)) == type_sequence(
        cur_cls, set(cur_classes)
    )


def hero_type_qname(entity: dict) -> str | None:
    """The HeroType class: used exactly once directly and once inside a Vector."""
    types = [f["declared_type"] for f in entity["fields"] if f["trait_kind"] == "slot"]
    for t in types:
        if t.startswith("__AS3__.vec::Vector.<") and types.count(t) == 1:
            inner = t[len("__AS3__.vec::Vector.<") : -1]
            if types.count(inner) == 1:
                return inner
    return None


def field_of_type(cls: dict, declared_type: str) -> dict | None:
    for f in cls["fields"]:
        if f["trait_kind"] == "slot" and f["declared_type"] == declared_type:
            return f
    return None


def field_at_offset(cls: dict, offset: int | None) -> dict | None:
    if offset is None:
        return None
    for f in cls["fields"]:
        if f["trait_kind"] == "slot" and f["byte_offset"] == offset:
            return f
    return None


def build_carried(
    prev_classes: dict[str, dict],
    cur_classes: dict[str, dict],
    prev_entity: dict,
    cur_entity: dict,
    ic_offset_cur: int | None,
    ic_offset_prev: int | None,
    game_offset_cur: int | None,
) -> dict:
    """Sections whose semantics come from a previous build.

    A section is only carried when the target class's layout fingerprint proves
    the field order and type shapes did not move; otherwise it is flagged so the
    caller can refuse to trust it.
    """
    carried: dict = {}

    # --- HeroType -----------------------------------------------------------
    cur_hero_q = hero_type_qname(cur_entity)
    prev_hero_q = hero_type_qname(prev_entity)
    if cur_hero_q in cur_classes and prev_hero_q in prev_classes:
        cur_hero, prev_hero = cur_classes[cur_hero_q], prev_classes[prev_hero_q]
        entry = field_of_type(cur_entity, cur_hero_q)
        named = [
            {
                "name": f["name"],
                "offset_hex": f["byte_offset_hex"],
                "type": f["declared_type"],
            }
            for f in cur_hero["fields"]
            if f["trait_kind"] == "slot" and not f["name"].startswith("_-")
        ]
        carried["herotype"] = {
            "qname": cur_hero_q,
            "prev_qname": prev_hero_q,
            "layout_unchanged": layout_unchanged(prev_hero, cur_hero, prev_classes, cur_classes),
            "entity_offset_hex": entry["byte_offset_hex"] if entry else None,
            "instance_size_hex": cur_hero["instance_size_hex"],
            "fields": named,
        }

    # --- InputController ----------------------------------------------------
    # Exact resolution: the Entity's own input_controller field, per build.
    cur_field = field_at_offset(cur_entity, ic_offset_cur)
    prev_field = field_at_offset(prev_entity, ic_offset_prev)
    cur_q = cur_field["declared_type"] if cur_field else None
    prev_q = prev_field["declared_type"] if prev_field else None
    cur_cls = cur_classes.get(cur_q) if cur_q else None
    prev_cls = prev_classes.get(prev_q) if prev_q else None

    if cur_cls is not None and prev_cls is not None:
        unchanged = layout_unchanged(prev_cls, cur_cls, prev_classes, cur_classes)
        player = field_of_type(cur_cls, cur_entity["qname"])
        game_ref = field_at_offset(cur_entity, game_offset_cur)
        game_q = game_ref["declared_type"] if game_ref else None
        game_back = field_of_type(cur_cls, game_q) if game_q else None
        carried["input_controller"] = {
            "qname": cur_q,
            "prev_qname": prev_q,
            "layout_unchanged": unchanged,
            "entity_offset_hex": cur_field["byte_offset_hex"],
            "instance_size_hex": cur_cls["instance_size_hex"],
            "player_backref_hex": player["byte_offset_hex"] if player else None,
            "game_backref_hex": game_back["byte_offset_hex"] if game_back else None,
            # Carried only because the fingerprint above proved the layout identical.
            "cooked_mask_hex": "0x54" if unchanged else None,
            "committed_mask_hex": "0x3C" if unchanged else None,
            "device_hex": "0x40" if unchanged else None,
        }

    return carried



def qname_from_path(path: Path) -> str:
    """Recover a class qname from its FFDec output filename."""
    m = TOKEN.search(path.name)
    if m:
        return m.group(1)
    return path.stem


def build_profile(args: argparse.Namespace) -> dict:
    abc = json.loads(Path(args.abc_analysis).read_text(encoding="utf-8"))
    prev = json.loads(Path(args.prev_profile).read_text(encoding="utf-8"))
    if "fields" not in prev:
        raise SystemExit("previous profile has no `fields` array; wrong file?")

    prev_qname = prev["entity"]["runtime_qname"]
    legacy_qname = prev["entity"]["old_qname"]

    prev_src = find_source(Path(args.prev_as3_dir), prev_qname)
    if prev_src is None:
        raise SystemExit(f"previous class {prev_qname} not found under {args.prev_as3_dir}")

    if args.current_entity_src:
        cur_src = Path(args.current_entity_src)
    else:
        if not args.current_as3_dir:
            raise SystemExit("need --current-entity-src or --current-as3-dir")
        cur_src = find_entity_source(Path(args.current_as3_dir), prev_src)

    print(f"current Entity source : {cur_src}")
    print(f"previous Entity source: {prev_src}")

    chain_a = align(prev_src, cur_src)
    chain_b = None
    if args.legacy_as3_dir:
        legacy_src = find_source(Path(args.legacy_as3_dir), legacy_qname)
        if legacy_src is None:
            print(f"warning: legacy class {legacy_qname} not found; single-chain mode", file=sys.stderr)
        else:
            print(f"legacy Entity source  : {legacy_src}")
            chain_b = align(legacy_src, cur_src)

    classes = {c["qname"]: c for c in abc["classes"]}

    entity_qname = args.current_entity_qname or qname_from_path(cur_src)
    if entity_qname not in classes:
        raise SystemExit(
            f"class {entity_qname!r} (from {cur_src.name}) is not in the ABC analysis; "
            "pass --current-entity-qname"
        )

    entity = classes[entity_qname]
    by_name = {f["name"]: f for f in entity["fields"]}

    gt_qname = next(
        (f["declared_type"] for f in entity["fields"] if f["byte_offset"] == 0x518),
        None,
    )
    if gt_qname is None or gt_qname not in classes:
        raise SystemExit("could not resolve GameType from Entity+0x518")
    gametype = classes[gt_qname]
    rosters = [f for f in gametype["fields"] if "Vector.<Entity>" in f["declared_type"]]
    locals_ = [f for f in gametype["fields"] if f["declared_type"] == "Entity"]
    if len(rosters) != 1 or len(locals_) != 1:
        raise SystemExit(
            f"{gt_qname}: expected exactly one Vector.<Entity> and one Entity field, "
            f"found {len(rosters)} and {len(locals_)}; resolve manually"
        )
    roster, local = rosters[0], locals_[0]

    # Load the previous build's class table now; the carried sections are
    # assembled after the semantic rows so they can use their resolved offsets.
    prev_classes: dict[str, dict] = {}
    prev_entity = None
    if args.prev_abc_analysis:
        prev_abc = json.loads(Path(args.prev_abc_analysis).read_text(encoding="utf-8"))
        prev_classes = {c["qname"]: c for c in prev_abc["classes"]}
        prev_entity = prev_classes.get(prev_qname)
        if prev_entity is None:
            print(f"warning: Entity {prev_qname} absent from previous ABC", file=sys.stderr)

    rows = []
    agree = disagree = unresolved = 0
    for f in prev["fields"]:
        sem = f["semantic"]
        prev_name = f.get("new_name")
        legacy_name = f.get("old_name")
        if not prev_name:
            unresolved += 1
            continue
        a = chain_a.get(prev_name, {}).get("new")
        b = chain_b.get(legacy_name, {}).get("new") if (chain_b and legacy_name) else None
        name = a or b
        if name is None:
            unresolved += 1
            continue
        cf = by_name.get(name)
        if cf is None:
            unresolved += 1
            continue
        status = "agree" if (a and b and a == b) else ("single_chain" if not b else "disagree")
        agree += status == "agree"
        disagree += status == "disagree"
        rows.append(
            {
                "semantic": sem,
                "legacy_name": legacy_name,
                "prev_name": prev_name,
                "new_name": name,
                "new_offset": cf["byte_offset"],
                "new_offset_hex": cf["byte_offset_hex"],
                "new_type": cf["declared_type"],
                "pool_kind": cf["pool_kind"],
                "chain_a_confidence": chain_a.get(prev_name, {}).get("confidence"),
                "chain_b_confidence": (chain_b or {}).get(legacy_name, {}).get("confidence")
                if (chain_b and legacy_name)
                else None,
                "two_chain_agreement": status == "agree",
                "evidence": "source_alignment_two_independent_chains",
                "live_validated": False,
            }
        )

    carried: dict = {}
    if prev_entity is not None:
        def prev_offset(semantic: str) -> int | None:
            return next(
                (f["new_offset"] for f in prev["fields"] if f["semantic"] == semantic), None
            )

        def cur_offset(semantic: str) -> int | None:
            return next((r["new_offset"] for r in rows if r["semantic"] == semantic), None)

        carried = build_carried(
            prev_classes,
            classes,
            prev_entity,
            entity,
            ic_offset_cur=cur_offset("input_controller"),
            ic_offset_prev=prev_offset("input_controller"),
            game_offset_cur=cur_offset("game_backref"),
        )

    profile = {
        "schema_version": "1",
        "kind": "build_rebind_profile",
        "status": "static_only_pending_live_validation",
        "read_only": True,
        "epoch_local_addresses_included": False,
        "build": {
            "buildid": args.buildid or "unknown",
            "gameplay_abc_sha256": abc["input_sha256"],
            "game_swz_sha256": args.game_swz_sha256,
            "abc_version": f"{abc['minor_version']}/{abc['major_version']}",
            "class_count": len(abc["classes"]),
        },
        "entity": {
            "qname": entity["qname"],
            "prev_qname": prev_qname,
            "legacy_qname": legacy_qname,
            "class_index": entity["class_index"],
            "instance_size": entity["instance_size"],
            "instance_size_hex": entity["instance_size_hex"],
            "u32_count": entity["u32_count"],
            "atom_count": entity["atom_count"],
            "double_count": entity["double_count"],
            "u32_start": entity["u32_start"],
            "atom_start": entity["atom_start"],
            "double_start": entity["double_start"],
        },
        "gametype": {
            "qname": gametype["qname"],
            "class_index": gametype["class_index"],
            "instance_size_hex": gametype["instance_size_hex"],
            "roster": {
                "name": roster["name"],
                "offset_hex": roster["byte_offset_hex"],
                "type": roster["declared_type"],
            },
            "local_entity": {
                "name": local["name"],
                "offset_hex": local["byte_offset_hex"],
                "type": local["declared_type"],
            },
        },
        "subobjects": {
            r["semantic"]: {"qname": r["new_type"], "entity_offset_hex": r["new_offset_hex"]}
            for r in rows
            if classify(r["new_type"]) == "atom"
        },
        "fields": rows,
        "summary": {
            "fields_total": len(rows),
            "two_chain_agree": agree,
            "two_chain_disagree": disagree,
            "unresolved": unresolved,
        },
        **carried,
    }
    return profile


def cmd_extract(args: argparse.Namespace) -> None:
    swf = Path(args.swf)
    abc = extract_abc(swf)
    sha = hashlib.sha256(abc).hexdigest()
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_bytes(abc)
    print(f"wrote {args.out} bytes={len(abc)} sha256={sha}")
    if args.emit_swf:
        # Minimal FWS wrapper so FFDec can decompile the raw ABC.
        movie_header = bytes([0x08, 0x00]) + struct.pack("<H", 24 << 8) + struct.pack("<H", 1)
        payload = struct.pack("<I", 0) + b"gameplay\x00" + abc
        tag = struct.pack("<H", (82 << 6) | 0x3F) + struct.pack("<I", len(payload))
        body = movie_header + tag + payload + struct.pack("<H", 1 << 6) + b"\x00\x00"
        header = b"FWS" + bytes([20]) + struct.pack("<I", 8 + len(body))
        Path(args.emit_swf).write_bytes(header + body)
        print(f"wrote {args.emit_swf} (FFDec input)")


def cmd_emit(args: argparse.Namespace) -> None:
    profile = build_profile(args)
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(profile, indent=2), encoding="utf-8")
    s = profile["summary"]
    print(f"\nwrote {args.out}")
    print(
        f"  entity={profile['entity']['qname']} size={profile['entity']['instance_size_hex']} "
        f"fields={s['fields_total']} agree={s['two_chain_agree']} "
        f"disagree={s['two_chain_disagree']} unresolved={s['unresolved']}"
    )
    print(
        f"  gametype={profile['gametype']['qname']} "
        f"roster={profile['gametype']['roster']['offset_hex']} "
        f"local={profile['gametype']['local_entity']['offset_hex']}"
    )


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    sub = ap.add_subparsers(dest="cmd", required=True)

    e = sub.add_parser("extract", help="extract gameplay ABC from BrawlhallaAir.swf")
    e.add_argument("--swf", required=True)
    e.add_argument("--out", required=True)
    e.add_argument("--emit-swf", default=None)
    e.set_defaults(func=cmd_extract)

    m = sub.add_parser("emit", help="align a build and write a rebind profile")
    m.add_argument("--abc-analysis", required=True)
    m.add_argument("--prev-profile", required=True)
    m.add_argument("--prev-as3-dir", required=True)
    m.add_argument("--current-as3-dir", default=None)
    m.add_argument("--current-entity-src", default=None)
    m.add_argument("--legacy-as3-dir", default=None)
    m.add_argument("--prev-abc-analysis", default=None)
    m.add_argument("--current-entity-qname", default=None)
    m.add_argument("--buildid", default=None)
    m.add_argument("--game-swz-sha256", default=None)
    m.add_argument("--out", required=True)
    m.set_defaults(func=cmd_emit)

    args = ap.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
