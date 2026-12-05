# Capabilities

Each engine advertises a `CapabilityDescriptor` (see `vp-types`).

## Required fields

- `engine` — `pixel | vector | paint`
- `engine_name`, `engine_version`
- `protocol` — e.g. `vp/0.1`
- `features` — engine-declared feature names
- `export_formats` — e.g. `png`, `svg`, `webp`

## Conventions (v0)

- Feature names are lowercase snake_case (`svg_export`, `layers`, `brush_stamps`, `tilemap`).
- Engines may add features freely; consumers must ignore unknown features.
- Style profile fields are capability-gated: an engine uses only hints it understands.
