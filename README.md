# Visual Protocol

Shared contract for the Visual Forge engine ecosystem (`pixelforge`, `vectorforge`, `paintforge`).

This repository defines **cross-engine invariants and envelope types** — not rendering logic and not engine-specific operation schemas.

## What it owns

- Agent contract invariants (stateful document, revision/optimistic concurrency, idempotency, inspect/preview/export loop, deterministic expectations).
- Capability descriptors (engine advertises what it supports).
- Asset references and style-profile schema (v0, capability-gated).
- Diagnostics/error envelope and preview/export metadata.
- Protocol wire version (`vp/0.1`) + additive crate/doc revisions (v0.2 types/docs).

## What it does NOT own

- Pixel/vector/paint document models.
- Rasterizers, brush engines, vector geometry engines.
- Engine-specific `apply` op payloads or tool parameter schemas.
- A `UniversalRenderer`.

## Crates

- `vp-types` — serde types for the shared contract.
- `vp-schema` — small schema/version helpers.

## Status

v0.x: intentionally minimal. Stabilize only fields proven by at least two engines. Breaking changes are allowed in v0.x and must be recorded in `docs/versioning.md`.

## Dev

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/status.sh --write
```
