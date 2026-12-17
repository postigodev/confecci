use crate::{cache::Cache, config::Config, encode, render};
use anyhow::{Context, Result, ensure};
use std::{path::PathBuf, time::Instant};
use windows::{
    Win32::{
        Foundation::{RECT, S_FALSE},
        System::Com::{
            CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
            CoUninitialize,
        },
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext},
            Shell::{
                DesktopWallpaper, FOLDERID_LocalAppData, IDesktopWallpaper, KF_FLAG_DEFAULT,
                SHGetKnownFolderPath,
            },
        },
    },
    core::{HSTRING, Interface, PWSTR},
};

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

// SAFETY: caller passes a null or terminated string allocated by the COM task allocator.
unsafe fn take_string(ptr: PWSTR) -> HSTRING {
    if ptr.is_null() {
        return HSTRING::new();
    }
    unsafe {
        let text = HSTRING::from_wide(ptr.as_wide());
        CoTaskMemFree(Some(ptr.0.cast()));
        text
    }
}

fn ids(shell: &IDesktopWallpaper) -> Result<Vec<HSTRING>> {
    let mut ids = Vec::new();
    unsafe {
        for i in 0..shell.GetMonitorDevicePathCount()? {
            let id = take_string(shell.GetMonitorDevicePathAt(i)?);
            ensure!(!id.is_empty(), "empty monitor ID at index {i}");
            ids.push(id);
        }
    }
    ids.sort_by(|a, b| a[..].cmp(&b[..]));
    Ok(ids)
}

fn dimensions(shell: &IDesktopWallpaper, id: &HSTRING) -> Result<Option<(u32, u32)>> {
    // The generated Result<RECT> wrapper loses S_FALSE for remembered, detached devices.
    let mut r = RECT::default();
    let hr = unsafe {
        (shell.vtable().GetMonitorRECT)(shell.as_raw(), windows::core::PCWSTR(id.as_ptr()), &mut r)
    };
    if hr == S_FALSE {
        return Ok(None);
    }
    hr.ok()?;
    ensure!(
        r.right > r.left && r.bottom > r.top,
        "invalid monitor rectangle"
    );
    Ok(Some((r.right.abs_diff(r.left), r.bottom.abs_diff(r.top))))
}

fn active(shell: &IDesktopWallpaper) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for id in ids(shell)? {
        let path = unsafe { take_string(shell.GetWallpaper(&id)?) };
        if !path.is_empty() {
            paths.push(PathBuf::from(path.to_os_string()));
        }
    }
    Ok(paths)
}

fn cache_dir() -> Result<PathBuf> {
    let base = unsafe {
        take_string(SHGetKnownFolderPath(
            &FOLDERID_LocalAppData,
            KF_FLAG_DEFAULT,
            None,
        )?)
    };
    ensure!(!base.is_empty(), "LocalAppData unavailable");
    Ok(PathBuf::from(base.to_os_string())
        .join("Confecci")
        .join("wallpapers"))
}

pub fn run(job: Option<(&Config, u64, bool)>) -> Result<()> {
    // This CLI thread exits immediately after the command.
    let old = unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    ensure!(!old.0.is_null(), "cannot enable physical pixel coordinates");
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    let _apartment = Apartment;
    let shell: IDesktopWallpaper = unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
        .context("cannot open IDesktopWallpaper in this session")?;
    let monitors = ids(&shell)?;
    let cache = if matches!(job, Some((_, _, false))) {
        Some(Cache::open(cache_dir()?)?)
    } else {
        None
    };
    let mut failed = 0;
    let mut attached = 0;
    let mut reserved = Vec::new();
    for id in monitors {
        let result = (|| -> Result<()> {
            let Some((w, h)) = dimensions(&shell, &id)? else {
                return Ok(());
            };
            let index = attached;
            attached += 1;
            println!("Display {}: {w}x{h} {id}", index + 1);
            let Some((cfg, seed, _)) = job else {
                return Ok(());
            };
            let local_seed = seed.wrapping_add(index as u64);
            let start = Instant::now();
            let canvas = render::generate(
                cfg,
                w,
                h,
                local_seed,
                cfg.monitors.shared_palette.then_some(seed),
            )?;
            if let Some(cache) = &cache {
                // Include detached monitors and earlier assignments even if the shell lags.
                let protected = match active(&shell) {
                    Ok(mut paths) => {
                        paths.extend_from_slice(&reserved);
                        Some(paths)
                    }
                    Err(e) => {
                        eprintln!(
                            "Cannot verify current wallpapers, using only empty slots: {e:#}"
                        );
                        None
                    }
                };
                let path = cache.save(protected.as_deref(), |file| encode(&canvas, file))?;
                reserved.push(path.clone());
                ensure!(
                    dimensions(&shell, &id)? == Some((w, h)),
                    "monitor changed during render"
                );
                unsafe {
                    shell.SetWallpaper(&id, &HSTRING::from(path.as_os_str()))?;
                }
                println!("  applied {}", path.display());
            } else {
                encode(&canvas, std::io::sink())?;
            }
            println!(
                "  seed {local_seed}, {:.1} ms",
                start.elapsed().as_secs_f64() * 1000.
            );
            Ok(())
        })();
        if let Err(error) = result {
            failed += 1;
            eprintln!("{id}: {error:#}");
        }
    }
    ensure!(failed == 0, "{failed} display operation(s) failed");
    ensure!(attached > 0, "no attached displays found");
    Ok(())
}
