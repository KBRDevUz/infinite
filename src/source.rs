//! Canonical source filename policy. Manifest and application suffixes are separate.
use std::path::Path;

/// Accept exactly the two current, case-sensitive source suffixes.
pub fn is_source(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("infy" | "infinite")
    )
}
