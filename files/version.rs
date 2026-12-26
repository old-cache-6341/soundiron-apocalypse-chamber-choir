//! Static build info for Soundiron Apocalypse Chamber Choir.

pub const BUILD_VERSION: &str  = "v2.5.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "715fb2b99ed6";
pub const BUILD_TIMESTAMP: u64 = 1796471314;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Soundiron Apocalypse Chamber Choir", BUILD_VERSION, BUILD_CHANNEL)
}
