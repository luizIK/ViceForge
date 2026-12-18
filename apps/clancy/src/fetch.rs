//! `clancy fetch` and `clancy unzip` (`clancy_net`): kept for scripts and older launchers; the
//! launcher (`Clancy Launcher.exe`) uses `clancy_net` itself.

use std::path::Path;

use anyhow::{Context, Result};

/// `clancy fetch`.
pub fn run(url: &str, out: Option<&Path>, location: bool, size: bool) -> Result<()> {
    if location {
        println!("{}", clancy_net::location(url)?);
        return Ok(());
    }
    if size {
        println!("{}", clancy_net::size(url)?);
        return Ok(());
    }
    clancy_net::download(url, out.context("a file to write the download to")?, |_, _| {})
}

/// `clancy unzip`.
pub fn unzip(archive: &Path, dir: &Path, members: &[String]) -> Result<()> {
    clancy_net::unzip(archive, dir, members)
}
