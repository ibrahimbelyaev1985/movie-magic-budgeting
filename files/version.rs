//! Static build info for Movie Magic Budgeting.

pub const BUILD_VERSION: &str  = "v1.6.3";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "d44203e0cfb6";
pub const BUILD_TIMESTAMP: u64 = 1746232802;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Movie Magic Budgeting", BUILD_VERSION, BUILD_CHANNEL)
}
