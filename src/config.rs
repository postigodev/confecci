use anyhow::{Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    #[cfg_attr(not(windows), allow(dead_code))]
    pub monitors: Monitors,
    #[serde(default)]
    pub schedule: Schedule,
    pub background: Background,
    pub assets: Assets,
    pub layout: Layout,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Monitors {
    #[serde(default)]
    #[cfg_attr(not(windows), allow(dead_code))]
    pub shared_palette: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Schedule {
    pub interval_minutes: u32,
}
impl Default for Schedule {
    fn default() -> Self {
        Self {
            interval_minutes: 60,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Background {
    pub palette: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assets {
    #[serde(default)]
    pub metadata: BTreeMap<String, Metadata>,
    pub directory: PathBuf,
    pub min_count: usize,
    pub max_count: usize,
}
#[derive(Default, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Overlap {
    Never,
    #[default]
    Allow,
    Prefer,
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Metadata {
    pub overlap: Overlap,
    pub solo: bool,
}
impl Default for Metadata {
    fn default() -> Self {
        Self {
            overlap: Overlap::Allow,
            solo: true,
        }
    }
}
impl Assets {
    pub fn policy(&self, path: &Path) -> Metadata {
        path.file_name()
            .and_then(|s| s.to_str())
            .and_then(|key| self.metadata.get(key))
            .copied()
            .unwrap_or_default()
    }
}
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields, default)]
pub struct Weights {
    pub solo: u32,
    pub compact: u32,
    pub loose: u32,
    pub balanced: u32,
}
impl Default for Weights {
    fn default() -> Self {
        Self {
            solo: 20,
            compact: 35,
            loose: 25,
            balanced: 20,
        }
    }
}
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Procedural,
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
#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    #[serde(default)]
    pub weights: Weights,
    #[serde(default)]
    pub rotation_degrees: f64,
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
            (1..=44640).contains(&cfg.schedule.interval_minutes),
            "interval_minutes must be 1..=44640"
        );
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
        let weights = l.weights;
        ensure!(
            [
                weights.solo,
                weights.compact,
                weights.loose,
                weights.balanced
            ]
            .iter()
            .any(|&w| w > 0),
            "at least one layout weight must be positive"
        );
        ensure!(
            (0.0..=180.0).contains(&l.rotation_degrees),
            "rotation_degrees must be in [0, 180]"
        );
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
    fn old_configs_keep_independent_colors() {
        let cfg = Config::parse(EXAMPLE).unwrap();
        assert!(!cfg.monitors.shared_palette);
        assert_eq!(cfg.schedule.interval_minutes, 60);
        let cfg = Config::parse(include_str!("../examples/procedural.toml")).unwrap();
        assert!(cfg.monitors.shared_palette);
        assert!(Config::parse(&format!("{EXAMPLE}\n[schedule]\ninterval_minutes=0")).is_err());
    }
    #[test]
    fn procedural_validation() {
        for bad in [
            "rotation_degrees = nan",
            "rotation_degrees = -1.0",
            "rotation_degrees = 181.0",
            "[layout.weights]\nsolo=0\ncompact=0\nloose=0\nbalanced=0",
            "[assets.metadata.\"a.png\"]\noverlap='invalid'",
        ] {
            assert!(
                Config::parse(&format!("{EXAMPLE}\n{bad}")).is_err(),
                "{bad}"
            );
        }
    }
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
