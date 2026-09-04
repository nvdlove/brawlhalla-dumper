#!/usr/bin/env python3
"""Fix the class_catalog.rs test fixtures (Phase 3C.1).

The old `build_table` wrote the String pointer directly into the traits
qname slot: `mn = traits + 0x80`, `mn + 8 == traits + 0x88` is the qname
field itself, so `resolve_traits_metadata` read the String object as if it
were a Multiname and got an empty name.

Fix: point `traits + 0x88` at a Multiname at `traits + 0x40` whose name
slot (`+0x8`) holds the String pointer (mirrors the passing traits.rs
fixtures). `traits + 0x40` does not collide with any traits field
(0x18 super, 0x28 closure, 0xF0 slots, 0xFD kind) nor with the next
traits object (+0x100 stride).
"""
import io

p = 'src/live/runtime/class_catalog.rs'
s = io.open(p, encoding='utf-8', newline='').read()

old1 = '''            // Traits object: qname multiname -> the same string
            let mn = traits + 0x80;
            // mn + 8 == traits + 0x88: the multiname's name string. Write it
            // exactly once (a second write here would clobber it).
            m.write_u64(mn + 8, strp);'''
new1 = '''            // Traits qname -> a Multiname whose name string is the same
            // String. The Multiname lives at traits + 0x40 (no overlap with
            // the 0x88 qname slot or any traits field).
            let mn = traits + 0x40;
            m.write_u64(traits + 0x88, mn);
            m.write_u64(mn + 0x8, strp);'''
assert s.count(old1) == 1, 'build_table block not found exactly once'
s = s.replace(old1, new1, 1)

old2 = '''        let other = put_str(&mut m, STR_BASE + 0x4000, "OtherThing");
        let traits = 0x0000_7000_0000_9000;
        m.write_u64(traits + 0x80 + 8, other);'''
new2 = '''        let other = put_str(&mut m, STR_BASE + 0x4000, "OtherThing");
        let traits = 0x0000_7000_0000_9000;
        let mn = traits + 0x40;
        m.write_u64(mn + 0x8, other);'''
assert s.count(old2) == 1, 'mismatch fixture block not found exactly once'
s = s.replace(old2, new2, 1)

io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('class_catalog.rs fixtures fixed')
