# Address Type System

**Module**: `src/live_design/address.rs`
**Status**: implemented in Phase 3A (pure, no process access)

## 1. Categories

| Type | Meaning |
|---|---|
| `AbsoluteAddress(u64)` | canonical absolute address in the target process |
| `ModuleBase(u64)` | base address of a loaded module (target view) |
| `ModuleRva(u64)` | relative virtual address inside a module image |
| `ObjectFieldOffset(u32)` | fixed object-field offset (e.g. `Entity.damage` = 0x5D8) |
| `PointerChainStep(u32)` | one pointer indirection step in a traversal chain |
| `VtableRva(u64)` | RVA of a vtable inside the AIR module image |
| `VtableSlot(u32)` | slot index into a vtable (x64 entry = slot * 8) |
| `AbcSlotId(u32)` | ABC `slot_id` trait payload (declaration order) |
| `PoolIndex(u32)` | ABC pool position (u32/atom/double pool) |

## 2. Operations (explicit, checked)

Only these pair operations exist. There is **no** generic `Add`/`Sub`, so
unrelated categories cannot be combined by accident (a compile error, not a
runtime check).

```
ModuleBase + ModuleRva         -> AbsoluteAddress   (checked_add_rva)
AbsoluteAddress + ObjectFieldOffset -> AbsoluteAddress (checked_add_field)
AbsoluteAddress + PointerChainStep  -> AbsoluteAddress (checked_add_step)
VtableRva + VtableSlot         -> u64 entry RVA      (checked_entry_rva, slot * 8)
```

Every operation returns `Option` and yields `None` on overflow — addresses
never silently wrap.

## 3. Pointer invariants

- `is_canonical_user()`: address <= 2^48 - 1.
- `is_valid_pointer()`: non-null and canonical (validation Level 1).
- `is_8byte_aligned()`: required for most Tamarin pointer fields.

## 4. Separation policy

- `AbsoluteAddress`, `ModuleBase`, `ModuleRva`, ... are distinct wrapper
  structs with no shared arithmetic trait.
- A `ModuleRva` cannot be added to an `AbsoluteAddress`; a `PoolIndex` cannot
  be used where a `VtableSlot` is expected.
- Converting between categories always goes through an explicit, checked,
  named method.

## 5. Test coverage

- overflow returns `None` for every operation pair
- canonicality, non-null, and alignment checks
- category markers exercised by `live design-check` (typed_addresses section)
