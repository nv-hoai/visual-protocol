# Style Profile (v0)

A `StyleProfile` describes visual intent in an engine-agnostic envelope.

- `name`: profile id (e.g. `flat-cartoon`, `pixel-16bit`, `watercolor`).
- `hints`: namespaced key/value map. Engines read only keys they support.

## Namespace convention

- `pixel.*` — PixelForge hints (palette, dither, sprite scale...)
- `vector.*` — VectorForge hints (stroke, corner radius, fill rules...)
- `paint.*` — PaintForge hints (brush, texture, blend defaults...)
- `common.*` — cross-engine hints (color mood, contrast, etc.)

v0 keeps `hints` open (`serde_json::Value`) to avoid premature schema lock-in. Promote specific keys to typed fields only after two-engine real use.
