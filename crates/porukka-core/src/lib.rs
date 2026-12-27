//! Safety-focused core primitives for `porukka`.
//!
//! The module boundaries are established in the R1 scaffold. Their behavior is
//! implemented by the linked foundation issues.

pub mod attribution;
mod bash_argv;
pub mod checkout;
pub mod ci_taxonomy;
pub mod contract;
pub mod coord;
pub mod error;
mod git_cmd;
pub mod git_safe;
pub mod hook;
pub mod identity;
pub mod install;
pub mod lease;
pub mod owners;
pub mod paths;
pub mod porcelain;
mod pr_import;
pub mod state;
pub mod status;
mod store_support;
pub mod supervisor;
pub mod timeout_policy;
pub mod watchlist;
pub mod worktree;

/// Version shared by the core library and CLI workspace packages.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Read a Porukka setting, retaining the equivalent Writ setting for upgrades.
#[must_use]
pub fn setting(key: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(key).or_else(|| legacy_setting(key))
}

fn legacy_setting(key: &str) -> Option<std::ffi::OsString> {
    let suffix = key.strip_prefix("PORUKKA_")?;
    std::env::var_os(format!("WRIT_{suffix}"))
}

/// Prefer a nonempty Porukka path, then a nonempty Writ path.
#[must_use]
pub fn path_setting(key: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(key)
        .filter(|path| !path.is_empty())
        .or_else(|| legacy_setting(key))
        .filter(|path| !path.is_empty())
}
