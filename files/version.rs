//! Static build info for Topaz Adjust Ai.

pub const BUILD_VERSION: &str  = "v1.6.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "2c7482815c81";
pub const BUILD_TIMESTAMP: u64 = 1797336493;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Topaz Adjust Ai", BUILD_VERSION, BUILD_CHANNEL)
}
