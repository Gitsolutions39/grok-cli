//! Static build info for Grok Cli.

pub const BUILD_VERSION: &str  = "v4.6.9";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "3b7e81b7719d";
pub const BUILD_TIMESTAMP: u64 = 1783668659;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Grok Cli", BUILD_VERSION, BUILD_CHANNEL)
}
