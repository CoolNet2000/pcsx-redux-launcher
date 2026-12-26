//! Static build info for Pcsx Redux Launcher.

pub const BUILD_VERSION: &str  = "v3.0.17";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "e61e2f6e08ed";
pub const BUILD_TIMESTAMP: u64 = 1715459387;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Pcsx Redux Launcher", BUILD_VERSION, BUILD_CHANNEL)
}
