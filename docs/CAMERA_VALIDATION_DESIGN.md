# Camera Validation Design

**Status**: design only (Phase 3A)

## 1. Static evidence

Static AS3 class evidence for `CameraController`:

| Field | Offset | Type |
|---|---|---|
| `Game` | 0x80 | GameType |
| `cameraBounds` | 0x68 | Rectangle |
| `cameraZoom` | 0xD0 | Number |

## 2. Candidate graph

```mermaid
flowchart TD
    GT[GameType] -->|candidate CameraController field| CC[CameraController]
    CC -->|Game @ 0x80| BACK[must point back to the same GameType]
    CC -->|cameraBounds @ 0x68| B[readable Rectangle]
    CC -->|cameraZoom @ 0xD0| Z[finite Number]
```

## 3. Duplicate-name policy

`GameType` contains **two** fields named `cameraSettings` with different
inferred types/offsets:

| Field | Inferred type | Offset |
|---|---|---|
| `cameraSettings` | LessonManager | 0x4A8 |
| `cameraSettings` | CameraController | 0x608 |

This is a static ambiguity. Selection must use:

1. declared-type evidence,
2. pointer/vtable evidence,
3. the back-reference at `CameraController + 0x80`,
4. `cameraZoom` finite/plausible,
5. `cameraBounds` readable.

A field is **never** selected by the name `cameraSettings` alone. Historical
camera pointer chains in `minioffsets.txt` remain reference-only until live
validated.
