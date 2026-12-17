use anyhow::{Context, Result, bail};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

const SLOTS: usize = 32;
pub struct Cache {
    dir: PathBuf,
    _lock: File,
}

impl Cache {
    pub fn open(dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&dir)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join("shuffle.lock"))?;
        lock.try_lock()
            .context("cannot lock cache, another shuffle may be running")?;
        Ok(Self { dir, _lock: lock })
    }

    // Only our numbered slots may be recycled. Never enumerate/delete arbitrary PNGs.
    pub fn save(
        &self,
        protected: Option<&[PathBuf]>,
        write: impl FnOnce(&File) -> Result<()>,
    ) -> Result<PathBuf> {
        let mut candidates = Vec::new();
        for i in 0..SLOTS {
            let path = self.dir.join(format!("wallpaper-{i:02}.png"));
            if protected
                .unwrap_or_default()
                .iter()
                .any(|p| same_name(p, &path))
            {
                continue;
            }
            match fs::symlink_metadata(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    candidates.push((None, path));
                    break;
                }
                Ok(m) if protected.is_some() && m.is_file() => {
                    candidates.push((Some(m.modified()?), path))
                }
                _ => continue,
            }
        }
        candidates.sort_by_key(|c| c.0);
        for (existing, path) in candidates {
            if existing.is_some() && fs::remove_file(&path).is_err() {
                continue;
            }
            let file = File::create_new(&path)
                .with_context(|| format!("cannot create {}", path.display()))?;
            let result = write(&file);
            drop(file);
            if let Err(e) = result {
                let _ = fs::remove_file(&path);
                return Err(e);
            }
            return Ok(path);
        }
        bail!("all wallpaper cache slots are protected or unavailable")
    }
}

fn same_name(a: &Path, b: &Path) -> bool {
    // Conservatively reserve matching basenames even through path aliases.
    a.file_name()
        .zip(b.file_name())
        .is_some_and(|(x, y)| x.eq_ignore_ascii_case(y))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_and_protected() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("confecci-cache-{}", rand::random::<u64>()));
        let cache = Cache::open(dir.clone())?;
        assert!(Cache::open(dir.clone()).is_err());
        let first = cache.save(None, |_| Ok(()))?;
        let unrelated = dir.join("mine.png");
        fs::write(&unrelated, "keep")?;
        fs::write(&first, "active")?;
        let active = [PathBuf::from("WALLPAPER-00.PNG")];
        for _ in 0..SLOTS + 4 {
            cache.save(Some(&active), |_| Ok(()))?;
        }
        assert!(cache.save(None, |_| Ok(())).is_err());
        assert_eq!(fs::read_to_string(first)?, "active");
        assert_eq!(fs::read_to_string(unrelated)?, "keep");
        assert_eq!(fs::read_dir(&dir)?.count(), SLOTS + 2);
        assert!(
            cache
                .save(Some(&active), |_| bail!("simulated failure"))
                .is_err()
        );
        assert_eq!(fs::read_dir(&dir)?.count(), SLOTS + 1);
        drop(cache);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
