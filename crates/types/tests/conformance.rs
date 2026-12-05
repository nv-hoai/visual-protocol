//! Conformance fixtures for the vp contract.
//!
//! Engines should emit these exact shapes (codes, envelope fields, state)
//! so cross-engine consumers can rely on one contract. These tests pin the
//! canonical payloads that docs/examples.md describes.

use serde_json::json;
use vp_types::codes;
use vp_types::{
    CapabilityDescriptor, DocumentState, EngineKind, ErrorEnvelope, ExportMetadata, PreviewMetadata,
};

#[test]
fn canonical_revision_mismatch_envelope() {
    let e = ErrorEnvelope::new(codes::REVISION_MISMATCH, "expected 2, got 3")
        .with_hint("refetch document state and retry with the current revision")
        .with_details(json!({"expected_revision": 2, "current_revision": 3}));
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["code"], "revision_mismatch");
    assert_eq!(v["message"], "expected 2, got 3");
    assert!(v["hint"].as_str().unwrap().contains("refetch"));
    assert_eq!(v["details"]["expected_revision"], 2);
    assert_eq!(v["details"]["current_revision"], 3);
    // round-trips
    let back: ErrorEnvelope = serde_json::from_value(v).unwrap();
    assert_eq!(back, e);
}

#[test]
fn canonical_no_document_envelope_omits_optional_fields() {
    let e = ErrorEnvelope::new(codes::NO_DOCUMENT, "create a document first");
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["code"], "no_document");
    assert!(v.get("hint").is_none());
    assert!(v.get("details").is_none());
}

#[test]
fn document_state_shape() {
    let s = DocumentState {
        document_id: "doc_1".into(),
        revision: 7,
    };
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(v, json!({"document_id": "doc_1", "revision": 7}));
}

#[test]
fn capability_descriptor_shape() {
    let c = CapabilityDescriptor {
        engine: EngineKind::Vector,
        engine_name: "vectorforge".into(),
        engine_version: "0.1.0".into(),
        protocol: "vp/0.1".into(),
        features: vec!["svg_export".into()],
        export_formats: vec!["svg".into(), "png".into()],
    };
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["engine"], "vector");
    assert_eq!(v["protocol"], "vp/0.1");
    assert_eq!(v["export_formats"], json!(["svg", "png"]));
}

#[test]
fn export_and_preview_metadata_shapes() {
    let e = ExportMetadata {
        format: "png".into(),
        path: Some("/tmp/out.png".into()),
        width_px: Some(64),
        height_px: Some(64),
        bytes: Some(1234),
    };
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["format"], "png");
    assert_eq!(v["bytes"], 1234);

    let p = PreviewMetadata {
        format: "png".into(),
        width_px: 64,
        height_px: 64,
        uri: Some("/tmp/prev.png".into()),
    };
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(v["uri"], "/tmp/prev.png");
}
