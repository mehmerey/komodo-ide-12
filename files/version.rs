//! Static build info for Komodo Ide 12.

pub const BUILD_VERSION: &str  = "v2.3.29";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "fd211d0bb45a";
pub const BUILD_TIMESTAMP: u64 = 1746357374;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Komodo Ide 12", BUILD_VERSION, BUILD_CHANNEL)
}
