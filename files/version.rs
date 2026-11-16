//! Static build info for Teamviewer Remote 16.

pub const BUILD_VERSION: &str  = "v3.4.4";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "225eb84ab24f";
pub const BUILD_TIMESTAMP: u64 = 1751642744;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Teamviewer Remote 16", BUILD_VERSION, BUILD_CHANNEL)
}
