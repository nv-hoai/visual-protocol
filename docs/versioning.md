# Versioning

- Protocol version: `vp/0.1` (v0.x).
- v0.x allows breaking changes. Every breaking change must be noted in this file.
- Promotion rule: stabilize a field/contract only after at least **two engines** use it in a real flow.
- Engine-specific operation schemas are versioned by each engine, not here.

## Changes

- 2026-12-05: v0.1 initial skeleton — capability descriptor, asset ref, style profile (hints map), diagnostics/error envelope, preview/export metadata, document state.

- 2026-12-05: v0.2 (backward-compatible) — `ErrorEnvelope` gains optional `hint` and structured `details`; added `codes` constants; added `docs/examples.md` conformance examples; clarified canonical revision/idempotency field names.
- 2026-12-05: v0.2 (backward-compatible) — added `crates/types/tests/conformance.rs` (pinned contract payloads) and response-key convention: engines keep engine-specific success keys plus shared vp fields (`document_state`, `vp_error`).
