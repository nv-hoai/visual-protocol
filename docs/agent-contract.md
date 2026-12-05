# Agent Contract (v0)

Engines in the Visual Forge ecosystem expose agent-facing tools. Tool *names/params* may differ by engine, but these invariants hold:

## Invariants

1. **Stateful document**: create returns a document identity; subsequent ops reference it.
2. **Revisioned**: mutating ops advance a monotonic `revision`. Clients may pass expected revision for optimistic concurrency.
   - Canonical field name: `expected_revision`.
   - Conflict should return code `revision_mismatch` with `details.current_revision` (and optional `hint`).
3. **Idempotency**: engines should support an idempotency key for mutating requests where practical (engine-defined surface).
   - Canonical field name: `idempotency_key`.
   - Replay wins over conflict and must not mutate.
4. **Inspectable**: engine provides a way to inspect structural state and obtain a preview image (for vision-capable agents).
5. **Exportable**: engine can export deterministic artifacts (format declared in capabilities).
6. **Diagnostics**: failures return structured diagnostics (`code`, `message`, optional `path`), not only prose. `ErrorEnvelope` may include `hint` and structured `details`.
7. **Deterministic where declared**: same inputs + same engine version => same output for deterministic modes; non-deterministic features must be explicit.

See `docs/examples.md` for conformance payload examples.

## Shared envelope types

See `vp-types`: `DocumentState`, `CapabilityDescriptor`, `Diagnostic`, `ErrorEnvelope`, `PreviewMetadata`, `ExportMetadata`.

## Response-key conventions (v0.2 guidance)

Engines keep their engine-specific success keys for compatibility (`success` in pixelforge, `ok` in vectorforge/paintforge MCP) **and** include the shared vp fields alongside:

- `document_state` (`vp_types::DocumentState`) on success responses that mutate/return state.
- `vp_error` (`vp_types::ErrorEnvelope`) on error responses, alongside any legacy engine error field.

Consumers should read the vp fields; the engine-specific keys are not contract. Conformance payloads are pinned in `crates/types/tests/conformance.rs`.

## Non-goal

This contract does not standardize pixel/vector/paint operation payloads.
