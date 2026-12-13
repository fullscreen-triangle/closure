//! `closure update`: find, verify and install a newer release.
//!
//! A release is described by a manifest at a fixed address (by default
//! `https://groupbench.com/download/closure/latest.json`):
//!
//! ```json
//! {"version": "0.2.0", "url": "https://…/closure-0.2.0-windows-x64-setup.exe",
//!  "sha256": "…", "notes": "…"}
//! ```
//!
//! The installer is downloaded to a temporary folder and run only if its
//! SHA-256 matches the manifest. Nothing is sent but the two requests.

use super::Context;
use anyhow::{Context as _, Result, bail};
use clap::Args as ClapArgs;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// Where the manifest of the latest release lives.
pub const MANIFEST: &str = "https://groupbench.com/download/closure/latest.json";

/// `closure update`.
#[derive(Debug, ClapArgs)]
pub struct Args {
    /// Only say whether a newer release exists.
    #[arg(long)]
    check: bool,

    /// The manifest to read.
    #[arg(long, env = "CLOSURE_UPDATE_URL", default_value = MANIFEST)]
    manifest: String,
}

/// A release manifest.
#[derive(Debug, Deserialize)]
pub struct Release {
    /// Its version, `MAJOR.MINOR.PATCH`.
    pub version: String,
    /// Where its installer is.
    pub url: String,
    /// The installer's SHA-256, in hex.
    pub sha256: String,
    /// What changed.
    #[serde(default)]
    pub notes: String,
}

/// `MAJOR.MINOR.PATCH` as numbers; anything after a `-` or `+` is ignored.
fn parse(v: &str) -> Option<(u64, u64, u64)> {
    let core = v.trim().trim_start_matches('v');
    let core = core.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((parts.next()??, parts.next()??, parts.next()??))
}

/// Whether `latest` is newer than `current`.
#[must_use]
pub fn newer(latest: &str, current: &str) -> bool {
    matches!((parse(latest), parse(current)), (Some(l), Some(c)) if l > c)
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// Run `closure update`.
pub fn run(ctx: &Context, args: &Args) -> Result<()> {
    let current = env!("CARGO_PKG_VERSION");
    let rt = tokio::runtime::Runtime::new()?;
    let client = reqwest::Client::builder()
        .user_agent(concat!("closure/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let release: Release = rt
        .block_on(async {
            client
                .get(&args.manifest)
                .send()
                .await?
                .error_for_status()?
                .json::<Release>()
                .await
        })
        .with_context(|| format!("could not read the release manifest at {}", args.manifest))?;
    let available = newer(&release.version, current);
    let payload = serde_json::json!({
        "current": current,
        "latest": release.version,
        "newer": available,
        "url": release.url,
        "notes": release.notes,
    });
    if args.check || !available {
        return ctx.emit(&payload, || {
            if available {
                println!(
                    "closure {} is available (this is {current}).",
                    release.version
                );
                println!("Run `closure update` to install it.");
            } else {
                println!("closure {current} is the latest release.");
            }
        });
    }
    if !release.url.starts_with("https://") {
        bail!(
            "the manifest names an installer that is not on https: {}",
            release.url
        );
    }
    eprintln!("downloading closure {} …", release.version);
    let bytes = rt.block_on(async {
        client
            .get(&release.url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await
    })?;
    let digest = hex(&Sha256::digest(&bytes));
    if !digest.eq_ignore_ascii_case(release.sha256.trim()) {
        bail!(
            "the installer's SHA-256 is {digest}, not {} as the manifest says; nothing was installed",
            release.sha256
        );
    }
    let name = release
        .url
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or("closure-setup.exe");
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, &bytes)?;
    if cfg!(windows) {
        eprintln!("installing closure {} …", release.version);
        // The installer closes this program's files as it replaces them, so
        // it runs detached and this process ends at once.
        std::process::Command::new(&path)
            .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART"])
            .spawn()
            .with_context(|| format!("could not start {}", path.display()))?;
        ctx.emit(&payload, || {
            println!("The installer for closure {} is running.", release.version);
        })
    } else {
        ctx.emit(&payload, || {
            println!(
                "Downloaded and verified {}; run it to install closure {}.",
                path.display(),
                release.version
            );
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("v1.0.0", "0.2.0"));
        assert!(!newer("0.2.0", "0.2.0"));
        assert!(!newer("0.1.9", "0.2.0"));
        assert!(!newer("latest", "0.2.0"));
        assert!(newer("0.2.1-rc1", "0.2.0"));
    }
}
