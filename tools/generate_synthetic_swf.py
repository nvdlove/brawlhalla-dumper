#!/usr/bin/env python3
"""Deterministic generator for the synthetic SWF/ABC test fixtures.

Produces byte-identical SWF files containing a real DoABC2 (tag 82) / DoABC
(tag 72) block for:

    class SyntheticEntity extends Object implements IDamageable, IEntity {
        public var entityID:uint;
        public var damage:Number;
        public var owner:Object;
        public var enabled:Boolean;
        public var target:SyntheticEntity;
    }

and a second class covering the full Tamarin pool classification:

    class SyntheticTypes extends Object {
        public var anyVal:*;      // atom
        public var intVal:int;    // u32
        public var uintVal:uint;  // u32
        public var boolVal:Boolean; // u32
        public var numVal:Number;   // double
        public var selfRef:SyntheticTypes; // atom
    }

The movie header FrameRate is FIXED8.8: 60.0 fps encodes as 60 * 256 = 0x3C00.

No network dependency. Run:  python tools/generate_synthetic_swf.py
"""
import hashlib
import os
import struct
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
FIXTURES = os.path.join(ROOT, "tests", "fixtures")

# FIXED8.8 movie-header frame rate: 60.0 fps -> raw 60 * 256 = 0x3C00
FRAME_RATE_FIXED8 = round(60.0 * 256)


def u30(v):
    """Encode an integer as an AVM2 U30 (max 30 bits)."""
    assert 0 <= v <= 0x3FFFFFFF, f"u30 out of range: {v}"
    out = bytearray()
    while True:
        b = v & 0x7F
        v >>= 7
        if v:
            out.append(b | 0x80)
        else:
            out.append(b)
            break
    return bytes(out)


def build_class_abc(class_name, super_name, fields, interfaces=()):
    """Build an ABC block for one class.

    fields: list of (field_name, type_str). Type '*' resolves to multiname 0
    (the Any sentinel).
    interfaces: tuple of interface QNames written into the instance_info
    `interfaces` array. Multiname layout:
        1 = class name, 2 = super name,
        3.. = interface names,
        then distinct other declared types,
        then one QName per field name.
    """
    # Multiname index map for every possible declared type / interface.
    mn_of = {class_name: 1, super_name: 2}
    iface_strings = []
    for iface in interfaces:
        if iface not in mn_of:
            mn_of[iface] = len(iface_strings) + 3
            iface_strings.append(iface)
    type_strings = []
    for _name, t in fields:
        if t == "*":
            continue
        if t not in mn_of:
            mn_of[t] = len(iface_strings) + len(type_strings) + 3
            type_strings.append(t)

    # String pool: index 0 implicit; then class, super, interfaces, types, names.
    strings = [class_name, super_name] + iface_strings + type_strings + [n for n, _t in fields]
    s_idx = {s: i for i, s in enumerate(strings, start=1)}

    out = bytearray()
    out += struct.pack("<HH", 0, 46)  # minor, major
    out += u30(0)  # cpool_int
    out += u30(0)  # cpool_uint
    out += u30(0)  # cpool_double
    # AVM2 pool counts include the reserved index-0 sentinel. We serialize
    # len(strings) real entries at indexes 1..N, so the count is N+1.
    out += u30(len(strings) + 1)  # cpool_string
    for s in strings:
        b = s.encode("utf-8")
        out += u30(len(b))
        out += b
    out += u30(2)  # cpool_namespace: index 0 sentinel + one real namespace
    out += bytes([0x08])  # NAMESPACE
    out += u30(0)  # name ""
    out += u30(0)  # cpool_namespace_set: no real entries

    # Number of real multinames; serialized pool count adds the index-0 Any sentinel.
    mn_count = 2 + len(iface_strings) + len(type_strings) + len(fields)
    # Field-name QName multinames follow type multinames in field order.
    field_mn = {}
    for i, (name, _t) in enumerate(fields, start=1):
        field_mn[name] = 2 + len(iface_strings) + len(type_strings) + i
    out += u30(mn_count + 1)
    out += bytes([0x07])
    out += u30(1)
    out += u30(s_idx[class_name])
    out += bytes([0x07])
    out += u30(1)
    out += u30(s_idx[super_name])
    for iface in iface_strings:
        out += bytes([0x07])
        out += u30(1)
        out += u30(s_idx[iface])
    for t in type_strings:
        out += bytes([0x07])
        out += u30(1)
        out += u30(s_idx[t])
    for name, _t in fields:
        out += bytes([0x07])
        out += u30(1)
        out += u30(s_idx[name])

    def mn_for_type(t):
        return 0 if t == "*" else mn_of[t]

    out += u30(3)  # method_count
    for _ in range(3):
        out += u30(0)  # param_count
        out += u30(0)  # return_type void
        out += u30(0)  # name
        out += bytes([0x00])  # flags
    out += u30(0)  # metadata_count
    out += u30(1)  # class_count
    out += u30(1)  # instance name mn
    out += u30(2)  # super mn
    out += bytes([0x00])  # flags
    out += u30(len(interfaces))  # interface_count
    for iface in interfaces:
        out += u30(mn_of[iface])
    out += u30(0)  # iinit = method 0
    out += u30(len(fields))  # instance trait_count
    for slot_id, (name, t) in enumerate(fields, start=1):
        out += u30(field_mn[name])  # field name mn
        out += bytes([0x00])  # kind 0 Slot
        out += u30(slot_id)
        out += u30(mn_for_type(t))
        out += u30(0)  # vindex
    out += u30(1)  # cinit = method 1
    out += u30(0)  # class trait_count
    out += u30(1)  # script_count
    out += u30(2)  # init = method 2
    out += u30(1)  # script trait_count
    out += u30(1)  # name = class mn
    out += bytes([0x04])  # kind 4 Class trait
    out += u30(1)  # slot_id
    out += u30(0)  # class_index
    out += u30(3)  # method_bodies
    for _ in range(3):
        out += u30(0)  # method
        out += u30(0)  # max_stack
        out += u30(1)  # local_count
        out += u30(8)  # init_scope_depth
        out += u30(8)  # max_scope_depth
        out += u30(1)  # code_length
        out += bytes([0x47])  # returnvoid
        out += u30(0)  # exception_count
        out += u30(0)  # body trait_count
    return bytes(out)


def build_entity_abc():
    return build_class_abc(
        "SyntheticEntity",
        "Object",
        [
            ("entityID", "uint"),
            ("damage", "Number"),
            ("owner", "Object"),
            ("enabled", "Boolean"),
            ("target", "SyntheticEntity"),
        ],
        interfaces=("IDamageable", "IEntity"),
    )


def build_types_abc():
    return build_class_abc(
        "SyntheticTypes",
        "Object",
        [
            ("anyVal", "*"),
            ("intVal", "int"),
            ("uintVal", "uint"),
            ("boolVal", "Boolean"),
            ("numVal", "Number"),
            ("selfRef", "SyntheticTypes"),
        ],
    )


def build_empty_abc():
    out = bytearray()
    out += struct.pack("<HH", 0, 46)
    for _ in range(12):
        out += u30(0)
    return bytes(out)


def build_rect(xmin, xmax, ymin, ymax):
    vals = [xmin, xmax, ymin, ymax]
    nbits = 1
    for v in vals:
        need = v.bit_length() + 1  # sign bit
        nbits = max(nbits, need)
    total = 5 + 4 * nbits
    v = 0
    v |= nbits << (4 * nbits)
    v |= (xmin & ((1 << nbits) - 1)) << (3 * nbits)
    v |= (xmax & ((1 << nbits) - 1)) << (2 * nbits)
    v |= (ymin & ((1 << nbits) - 1)) << nbits
    v |= ymax & ((1 << nbits) - 1)
    nbytes = (total + 7) // 8
    shift = nbytes * 8 - total
    return (v << shift).to_bytes(nbytes, "big"), nbits


def make_tag(code, payload):
    if len(payload) < 0x3F:
        return struct.pack("<H", (code << 6) | len(payload)) + payload
    return struct.pack("<HI", (code << 6) | 0x3F, len(payload)) + payload


def make_tag82(abc, flags=0, name=""):
    payload = struct.pack("<I", flags) + name.encode("utf-8") + b"\x00" + abc
    return make_tag(82, payload)


def build_swf_body(abc, tag_kind="82"):
    rect, _ = build_rect(0, 550, 0, 400)
    body = bytearray()
    body += rect
    body += struct.pack("<H", FRAME_RATE_FIXED8)  # FIXED8: 60.0 * 256 = 0x3C00
    body += struct.pack("<H", 1)   # frame count
    if tag_kind == "82":
        body += make_tag82(abc)
    elif tag_kind == "72":
        body += make_tag(72, abc)
    elif tag_kind == "two":
        body += make_tag82(abc)
        body += make_tag82(build_empty_abc())
    body += make_tag(0, b"")  # End tag
    return bytes(body)


def build_swf(signature, body, version=14):
    declared = 8 + len(body)
    hdr = signature.encode("ascii") + bytes([version]) + struct.pack("<I", declared)
    if signature == "FWS":
        return hdr + body
    if signature == "CWS":
        return hdr + zlib.compress(body)
    raise ValueError(signature)


def write(path, data):
    with open(path, "wb") as f:
        f.write(data)
    print(f"{path}: {len(data)} bytes, sha256={hashlib.sha256(data).hexdigest()}")


def main():
    os.makedirs(FIXTURES, exist_ok=True)
    entity_abc = build_entity_abc()
    types_abc = build_types_abc()

    as3 = """// Synthetic fixture class. This is NOT a current Brawlhalla binary.
// It exists only to prove AS3/ABC parser agreement, including the
// implements-interface list.
package {
    public class SyntheticEntity extends Object implements IDamageable, IEntity {
        public var entityID:uint;
        public var damage:Number;
        public var owner:Object;
        public var enabled:Boolean;
        public var target:SyntheticEntity;
    }
}
"""
    with open(os.path.join(FIXTURES, "synthetic_entity.as"), "w", encoding="utf-8") as f:
        f.write(as3)

    write(os.path.join(FIXTURES, "synthetic_entity.swf"),
          build_swf("FWS", build_swf_body(entity_abc, "82")))
    write(os.path.join(FIXTURES, "synthetic_entity_cws.swf"),
          build_swf("CWS", build_swf_body(entity_abc, "82")))
    write(os.path.join(FIXTURES, "synthetic_entity_tag72.swf"),
          build_swf("FWS", build_swf_body(entity_abc, "72")))
    write(os.path.join(FIXTURES, "synthetic_entity_two_blocks.swf"),
          build_swf("FWS", build_swf_body(entity_abc, "two")))
    write(os.path.join(FIXTURES, "synthetic_types.swf"),
          build_swf("FWS", build_swf_body(types_abc, "82")))

    malformed = os.path.join(FIXTURES, "malformed")
    os.makedirs(malformed, exist_ok=True)
    cases = {
        "truncated_header.bin": b"FWS\x0e\x00",
        "invalid_signature.bin": b"XXX\x0e\x00\x00\x00\x00",
        "declared_length_mismatch.bin": b"FWS\x0e" + struct.pack("<I", 99999) + b"\x00" * 20,
        "zws_unsupported.bin": b"ZWS\x0e" + struct.pack("<I", 100) + b"\x00" * 20,
        "truncated_rect.bin": b"FWS\x0e" + struct.pack("<I", 11) + b"\xF8\x00\x00",
        "bad_long_tag_length.bin": b"FWS\x0e" + struct.pack("<I", 400) + b"\x00" * 15
        + struct.pack("<HI", (82 << 6) | 0x3F, 0xFFFF) + b"\x00" * 10,
    }
    truncated_abc = build_empty_abc()[:-3]
    cases["truncated_abc_pool.bin"] = build_swf("FWS", build_swf_body(truncated_abc, "82"))
    overlong_abc = bytearray()
    overlong_abc += struct.pack("<HH", 0, 46)
    overlong_abc += u30(0)
    overlong_abc += u30(0)
    overlong_abc += u30(0)
    overlong_abc += bytes([0x01, 0x80, 0x00])
    cases["overlong_u30.bin"] = build_swf("FWS", build_swf_body(bytes(overlong_abc), "82"))
    for name, data in cases.items():
        write(os.path.join(malformed, name), data)

    entries = []
    for fname in sorted(os.listdir(FIXTURES)):
        # Never hash the checksum manifest into itself; doing so makes repeated
        # fixture generation depend on the previous run's manifest contents.
        if fname == "SHA256SUMS.txt":
            continue
        full = os.path.join(FIXTURES, fname)
        if os.path.isfile(full):
            with open(full, "rb") as f:
                entries.append(f"{hashlib.sha256(f.read()).hexdigest()}  {fname}")
    for fname in sorted(os.listdir(malformed)):
        full = os.path.join(malformed, fname)
        with open(full, "rb") as f:
            entries.append(f"{hashlib.sha256(f.read()).hexdigest()}  malformed/{fname}")
    sums_path = os.path.join(FIXTURES, "SHA256SUMS.txt")
    with open(sums_path, "w", encoding="utf-8") as f:
        f.write("\n".join(sorted(entries)) + "\n")
    print("wrote", sums_path)


if __name__ == "__main__":
    main()
