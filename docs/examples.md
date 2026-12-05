# Contract examples (v0.2 guidance)

Examples show envelope shape; engine-specific op payloads differ.

## Capability

```json
{
  "engine": "vector",
  "engine_name": "vectorforge",
  "engine_version": "0.1.0",
  "protocol": "vp/0.1",
  "features": ["vector_scene", "shapes.rect", "svg_export", "png_export", "revisioning.optimistic_concurrency"],
  "export_formats": ["svg", "png"]
}
```

## Create / mutation success (returns DocumentState)

```json
{ "document_id": "doc_123", "revision": 0 }
```

After mutation (`expected_revision` matches): `{ "document_id": "doc_123", "revision": 1 }`.

## Revision conflict (error)

```json
{
  "code": "revision_mismatch",
  "message": "expected 0, got 1",
  "hint": "refetch document state and retry with current revision",
  "details": { "expected_revision": 0, "current_revision": 1 }
}
```

## Export metadata

```json
{ "format": "png", "path": "out/output.png", "width_px": 128, "height_px": 128, "bytes": 763 }
```

## Recommended request fields (engine tool schema)

- `expected_revision` (u64) — optimistic concurrency check.
- `idempotency_key` (string, optional) — when supported, replay wins over conflict and must not mutate.
