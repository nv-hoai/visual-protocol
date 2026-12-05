# Ecosystem Backlog (formal checklist)

Scope: the Visual Forge ecosystem — `visual-protocol` (this repo), `vectorforge`, `paintforge`, `pixelforge`.
Every item is marked **DONE** (with commit + evidence) or **DESCOPED** (with reason). New items get added here, not in chat.

## Done

| # | Item | Evidence |
|---|------|----------|
| 1 | 3-repo architecture + GitHub remotes (visual-protocol public, vf/pt/pf private) | repos pushed: visual-protocol `9ec46b8`, vectorforge `58cfc00`, paintforge `04ed2c3`, pixelforge `19a9659` |
| 2 | Shared protocol crate (`vp-types` + `vp-schema`), not a universal renderer | `crates/types`, `crates/schema`; `cargo test --workspace` ok |
| 3 | Protocol v0.2: `ErrorEnvelope.hint/details`, `codes`, examples, versioning | `9ec46b8`; `crates/types/tests/conformance.rs` (5 tests ok) |
| 4 | Conformance fixtures pinning canonical payloads (envelope/state/capability/export/preview) | `31a96ee` — `cargo test -p vp-types` 5 passed |
| 5 | Per-engine conformance tests (vf/pt agent revision_mismatch shape; pf adapter shape) | vf `58cfc00`, pt `04ed2c3`, pf `19a9659` — pf-agent 6 lib tests ok |
| 6 | VectorForge: shapes rect/rounded_rect/circle/path/text, group nesting, tx/ty/scale/rotate, PNG warnings + `png_partial`, upsert-by-id apply, agent-loop CLI, ExportMetadata/PreviewMetadata, MCP stdio + `capability` tool | `2a481bc`; workspace tests ok (engine 7), MCP smoke shown |
| 7 | PaintForge: connected strokes, hardness/feather, eraser, blend modes incl. `destination_in` mask, textures (solid/noise/paper/pencil/watercolor/spray), validation warnings (color/range/hardness/texture), agent-loop CLI, MCP stdio + `capability` tool, layer-created warning | `a8e7aa5`; workspace tests ok, MCP smoke shown |
| 8 | Pixelforge vp-types alignment: `protocol_capability`, `engine_error_to_vp`, `document_state` adapters; handler paths (`err_output`/`create`/`apply`/`inspect`/`export`/`list_images`) emit `document_state` + `vp_error` | `c138b45`, `126c542`, `19a9659`; handler-level test `handler_responses_carry_vp_fields` in `crates/agent/tests/tools.rs` |
| 9 | Response-key convention documented (engine key + shared vp fields) | `9ec46b8` — `docs/agent-contract.md`, `docs/versioning.md` |
| 10 | P0 CLI fixes across engines: clean errors (no panic), required `--out`, `--help`, deny-unknown-fields, schema docs | per-repo commits; end-user subagent re-tests confirmed |

## Descoped (with reason)

| Item | Reason |
|------|--------|
| Full replacement of pixelforge internal response shapes with vp-only types | Breaking change to a mature MCP API; additive vp fields (`document_state`, `vp_error`) already cover conformance. Migration beyond that is mechanical and can be done handler-by-handler without contract change. |
| UniversalRenderer / identical tool semantics across engines | Explicitly rejected in plan: engines keep separate document models/renderers; only invariants are shared. |
| VectorForge full transform matrix in PNG v0 (rotate) | SVG is authoritative export; PNG v0 renders unrotated and warns (`rotate_is_svg_only_and_warns_in_png` test pins this). |
| PaintForge true material/texture system beyond presets | Preset textures + blend/mask modes shipped; a full material model is a product decision, not a backlog bug. |
| `vp-schema` JSON Schema generation | Placeholder by design until two engines consume generated schemas; types are the contract. |

## Open

(none — add new items here with an owner and evidence requirement)
