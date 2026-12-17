use anyhow::{Result, ensure};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub background: Background,
    pub assets: Assets,
    pub layout: Layout,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Background {
    pub palette: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assets {
    pub directory: PathBuf,
    pub min_count: usize,
    pub max_count: usize,
}
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Corner,
    Center,
    Scatter,
}
#[derive(Deserialize, Clone, Copy, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Anchor {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub mode: Mode,
    #[serde(default)]
    pub anchor: Anchor,
    pub min_scale: f64,
    pub max_scale: f64,
    pub margin: f64,
    #[serde(default)]
    pub allow_overlap: bool,
}

pub fn color(s: &str) -> Result<[u8; 3]> {
    ensure!(
        s.len() == 7 && s.starts_with('#') && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit),
        "expected #RRGGBB, got {s:?}"
    );
    let [_, r, g, b] = u32::from_str_radix(&s[1..], 16)?.to_be_bytes();
    Ok([r, g, b])
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let mut cfg = Self::parse(&std::fs::read_to_string(path)?)?;
        if let Some(base) = path.parent() {
            cfg.assets.directory = base.join(cfg.assets.directory);
        }
        Ok(cfg)
    }
    pub fn parse(s: &str) -> Result<Self> {
        let cfg: Self = toml::from_str(s)?;
        ensure!(
            !cfg.background.palette.is_empty(),
            "palette must contain at least one color"
        );
        for entry in &cfg.background.palette {
            color(entry)?;
        }
        let a = &cfg.assets;
        ensure!(!a.directory.as_os_str().is_empty(), "empty asset directory");
        ensure!(
            1 <= a.min_count && a.min_count <= a.max_count && a.max_count <= 64,
            "expected 1 <= min_count <= max_count <= 64"
        );
        let l = &cfg.layout;
        ensure!((0.0..0.5).contains(&l.margin), "margin must be in [0, 0.5)");
        ensure!(
            0.0 < l.min_scale && l.min_scale <= l.max_scale && l.max_scale <= 1.0,
            "expected 0 < min_scale <= max_scale <= 1"
        );
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../examples/confecci.toml");
    #[test]
    fn validation() {
        assert!(Config::parse(EXAMPLE).is_ok());
        for (from, to) in [
            ("#000000", "#g00000"),
            ("0.04", "nan"),
            ("0.10", "0.30"),
            ("max_count = 5", "max_count = 1"),
            ("corner", "edge"),
            ("allow_overlap", "typo"),
        ] {
            assert!(Config::parse(&EXAMPLE.replace(from, to)).is_err(), "{to}");
        }
    }
}
