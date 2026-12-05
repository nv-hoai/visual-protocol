//! Shared contract types for Visual Forge engines (PixelForge/VectorForge/PaintForge).
//!
//! This crate holds the **v0** cross-engine contract: envelopes and invariants,
//! not engine-specific render operations. Keep it small; stabilize only fields
//! proven by at least two engines.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Opaque document identifier (engine-defined format, stable within an engine).
pub type DocumentId = String;
/// Opaque session identifier.
pub type SessionId = String;
/// Monotonic document revision (engine-defined, compared for optimistic concurrency).
pub type Revision = u64;

/// Engine kind. New kinds may be added in v0.x.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineKind {
    Pixel,
    Vector,
    Paint,
}

/// Capability descriptor advertised by an engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityDescriptor {
    pub engine: EngineKind,
    pub engine_name: String,
    pub engine_version: String,
    /// Protocol version implemented (e.g. "vp/0.1").
    pub protocol: String,
    /// Named capabilities (e.g. "svg_export", "layers", "brush", "tilemap").
    pub features: Vec<String>,
    /// Supported export formats (e.g. "png", "svg", "webp").
    pub export_formats: Vec<String>,
}

/// Reference to an asset that may cross engine/composition boundaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetRef {
    /// URI or engine-local asset id (scheme decided by the producer).
    pub uri: String,
    /// Optional media type (e.g. "image/png", "image/svg+xml").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// Optional content hash for integrity/dedup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
}

/// Style profile (v0 skeleton). Engines read capability-gated fields they support.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct StyleProfile {
    /// Profile name/id (e.g. "flat-cartoon", "watercolor").
    pub name: String,
    /// Free-form, engine-interpreted hints. Keys are namespaced by convention
    /// (e.g. "pixel.palette", "vector.stroke_width", "paint.brush").
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hints: BTreeMap<String, serde_json::Value>,
}

/// Severity of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticLevel {
    Info,
    Warning,
    Error,
}

/// A structured diagnostic (validation, render warning, unsupported feature, etc.).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    /// Stable machine code (e.g. "unsupported_feature", "invalid_revision").
    pub code: String,
    pub message: String,
    /// Optional JSON pointer / path to the offending field or node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Diagnostic {
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            level: DiagnosticLevel::Error,
            code: code.into(),
            message: message.into(),
            path: None,
        }
    }

    pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            level: DiagnosticLevel::Warning,
            code: code.into(),
            message: message.into(),
            path: None,
        }
    }
}

/// Standard error envelope for tool/CLI responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorEnvelope {
    pub code: String,
    pub message: String,
    /// Optional recovery hint for an agent/user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Optional structured details (e.g. current_revision on conflict).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
}

impl ErrorEnvelope {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            hint: None,
            details: None,
            diagnostics: Vec::new(),
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
}

/// Canonical error codes for contract-level failures (v0.2 guidance).
pub mod codes {
    pub const NO_DOCUMENT: &str = "no_document";
    pub const REVISION_MISMATCH: &str = "revision_mismatch";
    pub const INVALID_REQUEST: &str = "invalid_request";
    pub const EXPORT_FAILED: &str = "export_failed";
}

/// Metadata about a rendered/exported artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMetadata {
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_px: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_px: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
}

/// Metadata about a preview image returned to an agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewMetadata {
    pub format: String,
    pub width_px: u32,
    pub height_px: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Document identity + revision, returned by stateful operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentState {
    pub document_id: DocumentId,
    pub revision: Revision,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_round_trips_json() {
        let cap = CapabilityDescriptor {
            engine: EngineKind::Vector,
            engine_name: "vectorforge".into(),
            engine_version: "0.1.0".into(),
            protocol: "vp/0.1".into(),
            features: vec!["svg_export".into(), "paths".into()],
            export_formats: vec!["png".into(), "svg".into()],
        };
        let json = serde_json::to_string(&cap).unwrap();
        let back: CapabilityDescriptor = serde_json::from_str(&json).unwrap();
        assert_eq!(cap, back);
    }

    #[test]
    fn diagnostic_helpers_set_level() {
        let err = Diagnostic::error("invalid_revision", "revision mismatch");
        assert_eq!(err.level, DiagnosticLevel::Error);
        let warn = Diagnostic::warning("clipped", "shape clipped to canvas");
        assert_eq!(warn.level, DiagnosticLevel::Warning);
    }

    #[test]
    fn style_profile_defaults_are_empty() {
        let p = StyleProfile::default();
        assert_eq!(p.name, "");
        assert!(p.hints.is_empty());
    }

    #[test]
    fn error_envelope_carries_hint_and_details() {
        let e = ErrorEnvelope::new(codes::REVISION_MISMATCH, "revision mismatch")
            .with_hint("fetch current revision")
            .with_details(serde_json::json!({"current_revision": 3}));
        let j = serde_json::to_value(&e).unwrap();
        assert_eq!(j["code"], "revision_mismatch");
        assert_eq!(j["hint"], "fetch current revision");
        assert_eq!(j["details"]["current_revision"], 3);
    }
}
