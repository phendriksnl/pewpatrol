//! Instellingen: de types staan in `pewpatrol-api` (gedeeld met de webapp); hier laden en opslaan.

use anyhow::Context;
pub use pewpatrol_api::{enabled, Config};
use std::path::{Path, PathBuf};

pub fn load(path: &Path) -> anyhow::Result<Config> {
    if !path.exists() {
        tracing::warn!("{} bestaat niet, standaardinstellingen", path.display());
        return Ok(Config::default());
    }
    let tekst = std::fs::read_to_string(path).with_context(|| format!("lezen {}", path.display()))?;
    toml::from_str(&tekst).with_context(|| format!("ongeldige config {}", path.display()))
}

/// Opslaan (vorige versie als `.vorig`).
pub fn save(path: &Path, cfg: &Config) -> anyhow::Result<()> {
    let tekst = format!("# PewPatrol-instellingen (ook te wijzigen in de webapp onder Instellingen)\n{}", toml::to_string_pretty(cfg)?);
    if path.exists() {
        let _ = std::fs::copy(path, path.with_extension("toml.vorig"));
    }
    std::fs::write(path, tekst).with_context(|| format!("schrijven {}", path.display()))
}

pub trait Paths {
    fn db_path(&self) -> PathBuf;
    fn ca_dir(&self) -> PathBuf;
    fn files_dir(&self) -> PathBuf;
}

impl Paths for Config {
    fn db_path(&self) -> PathBuf {
        self.data_dir.join("pewpatrol.db")
    }
    fn ca_dir(&self) -> PathBuf {
        self.data_dir.join("ca")
    }
    fn files_dir(&self) -> PathBuf {
        self.data_dir.join("bestanden")
    }
}
