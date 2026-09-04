#!/usr/bin/env python3
"""Phase 3C.1: make walk-runtime-classes emit a gated summary line (with
bytes_read) when the MultinameTraitsHashtable layout cannot be confirmed,
so the evidence and run manifest record the honest read counts."""
import io

p = 'src/live/cmds.rs'
s = io.open(p, encoding='utf-8', newline='').read()

old = '''        let table =
            crate::live::runtime::mnht::resolve_named_traits(&mut mem, nt).map_err(|e| {
                LiveError::RuntimeBlocker {
                    code: crate::live::error::EXIT_MNHT_LAYOUT_UNRESOLVED,
                    reason: format!("MultinameTraitsHashtable layout not confirmed: {e}"),
                }
            })?;'''
new = '''        let table =
            match crate::live::runtime::mnht::resolve_named_traits(&mut mem, nt) {
                Ok(t) => t,
                Err(e) => {
                    // Gated evidence line: record the honest read count even
                    // when the layout cannot be confirmed (the command still
                    // exits with the structured MNHT blocker code).
                    println!(
                        "live walk-runtime-classes: gated=true classes=0 reason=mnht_layout_unresolved bytes_read={} -> no catalog produced",
                        mem.bytes_read()
                    );
                    return Err(LiveError::RuntimeBlocker {
                        code: crate::live::error::EXIT_MNHT_LAYOUT_UNRESOLVED,
                        reason: format!("MultinameTraitsHashtable layout not confirmed: {e}"),
                    });
                }
            };'''
assert s.count(old) == 1, 'walk resolve_named_traits block not found'
s = s.replace(old, new, 1)
io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('cmds.rs: walk gated summary added')
