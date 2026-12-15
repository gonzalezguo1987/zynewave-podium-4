//! Static build info for Zynewave Podium 4.

pub const BUILD_VERSION: &str  = "v2.6.22";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "6574ca5701d4";
pub const BUILD_TIMESTAMP: u64 = 1787076400;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Zynewave Podium 4", BUILD_VERSION, BUILD_CHANNEL)
}
