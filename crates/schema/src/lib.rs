//! Schema/version helpers for the Visual Forge protocol.
//!
//! v0 is intentionally small: it declares the protocol version and provides
//! helpers for emitting machine-readable descriptors. JSON Schema generation can
//! be added when two engines consume it.

/// Current protocol version string.
pub const PROTOCOL_VERSION: &str = "vp/0.1";

/// Returns the protocol version as a JSON value (useful for manifests).
pub fn protocol_version_json() -> serde_json::Value {
    serde_json::json!({ "protocol": PROTOCOL_VERSION })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_version_is_stable() {
        assert_eq!(PROTOCOL_VERSION, "vp/0.1");
        assert_eq!(protocol_version_json()["protocol"], "vp/0.1");
    }
}
