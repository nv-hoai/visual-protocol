# Asset Reference (v0)

`AssetRef` identifies an asset produced or consumed by an engine.

- `uri` (required): engine-local id or URI. Schemes are producer-defined (`asset://`, `file://`, `pf://`, etc.).
- `media_type` (optional): IANA media type.
- `hash` (optional): content hash for integrity/dedup (algorithm encoded by producer convention, e.g. `sha256:...`).

Cross-engine composition resolves asset refs through the integration layer (future Visual Platform). v0 does not define a global resolver.
