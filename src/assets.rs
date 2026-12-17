use crate::layout::check_size;
use anyhow::{Context, Result, ensure};
use image::{ImageReader, Limits, RgbaImage};
use std::path::{Path, PathBuf};

pub fn discover(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("cannot read asset directory {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_file()
            && path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "webp"
                )
            })
        {
            files.push(path);
        }
    }
    files.sort();
    ensure!(
        !files.is_empty(),
        "no PNG, JPEG or WebP files in {}",
        dir.display()
    );
    Ok(files)
}

pub fn dimensions(path: &Path) -> Result<(u32, u32)> {
    let (w, h) = ImageReader::open(path)?.into_dimensions()?;
    check_size(w, h)?;
    Ok((w, h))
}

pub fn load(path: &Path, size: (u32, u32)) -> Result<RgbaImage> {
    let mut reader = ImageReader::open(path)?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(size.0);
    limits.max_image_height = Some(size.1);
    limits.max_alloc = Some(320 * 1024 * 1024);
    reader.limits(limits);
    let img = reader.decode()?;
    ensure!(
        (img.width(), img.height()) == size,
        "asset dimensions changed while rendering"
    );
    Ok(img.into_rgba8())
}
