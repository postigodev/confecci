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
            WindowsAndMessaging::{GetSystemMetrics, SM_CMONITORS},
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

struct MonitorIds {
    ids: Vec<HSTRING>,
    unreadable: bool,
}

fn collect_ids(entries: impl IntoIterator<Item = windows::core::Result<HSTRING>>) -> MonitorIds {
    let mut ids = Vec::new();
    let mut unreadable = false;
    for (i, entry) in entries.into_iter().enumerate() {
        match entry {
            Ok(id) if !id.is_empty() => ids.push(id),
            Ok(_) => {
                eprintln!("Warning: skipping empty or null monitor ID at index {i}");
            }
            Err(e) => {
                unreadable = true;
                eprintln!("Warning: skipping unreadable monitor ID at index {i}: {e}");
            }
        }
    }
    ids.sort_by(|a, b| a[..].cmp(&b[..]));
    ids.dedup();
    MonitorIds { ids, unreadable }
}

fn ids(shell: &IDesktopWallpaper) -> Result<MonitorIds> {
    let count = unsafe { shell.GetMonitorDevicePathCount()? };
    Ok(collect_ids((0..count).map(|i| unsafe {
        shell.GetMonitorDevicePathAt(i).map(|ptr| take_string(ptr))
    })))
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

fn verified_paths(
    initial: &MonitorIds,
    monitors: &MonitorIds,
    expected: i32,
    mut inspect: impl FnMut(&HSTRING) -> Result<(bool, PathBuf)>,
) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    // Empty placeholders are common. Only trust a stable snapshot whose attached
    // displays account for the independent Windows virtual-screen monitor count.
    ensure!(
        !initial.unreadable && !monitors.unreadable && initial.ids == monitors.ids,
        "incomplete or changed monitor list"
    );
    let mut attached = 0;
    for id in &monitors.ids {
        let (connected, path) = inspect(id)?;
        attached += i32::from(connected);
        if !path.as_os_str().is_empty() {
            paths.push(path);
        }
    }
    ensure!(
        expected > 0 && attached == expected,
        "could verify {attached} of {expected} displays"
    );
    Ok(paths)
}

fn active(shell: &IDesktopWallpaper, initial: &MonitorIds) -> Result<Vec<PathBuf>> {
    verified_paths(
        initial,
        &ids(shell)?,
        unsafe { GetSystemMetrics(SM_CMONITORS) },
        |id| {
            let connected = dimensions(shell, id)?.is_some();
            let path = unsafe { take_string(shell.GetWallpaper(id)?) };
            Ok((connected, PathBuf::from(path.to_os_string())))
        },
    )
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
    // Once any snapshot is incomplete, never recycle a slot during this run.
    let mut can_recycle = true;
    for id in &monitors.ids {
        let result = (|| -> Result<()> {
            let Some((w, h)) = dimensions(&shell, id)? else {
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
                let protected = if can_recycle {
                    match active(&shell, &monitors) {
                        Ok(mut paths) => {
                            paths.extend_from_slice(&reserved);
                            Some(paths)
                        }
                        Err(e) => {
                            can_recycle = false;
                            eprintln!(
                                "Cannot verify current wallpapers, using only empty slots: {e:#}"
                            );
                            None
                        }
                    }
                } else {
                    None
                };
                let path = cache.save(protected.as_deref(), |file| encode(&canvas, file))?;
                reserved.push(path.clone());
                ensure!(
                    dimensions(&shell, id)? == Some((w, h)),
                    "monitor changed during render"
                );
                unsafe {
                    shell.SetWallpaper(id, &HSTRING::from(path.as_os_str()))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_third_id_requires_independent_count() {
        let a = HSTRING::from("display-a");
        let b = HSTRING::from("display-b");
        let result = collect_ids([Ok(b.clone()), Ok(a.clone()), Ok(HSTRING::new())]);
        assert_eq!(result.ids, [a, b]);
        assert!(verified_paths(&result, &result, 3, |_| Ok((true, PathBuf::new()))).is_err());
        assert!(verified_paths(&result, &result, 2, |_| Ok((true, PathBuf::new()))).is_ok());
    }

    #[test]
    fn null_and_failed_entries_do_not_hide_later_ids() {
        let null = unsafe { take_string(PWSTR::null()) };
        let id = HSTRING::from("display");
        let result = collect_ids([
            Ok(null),
            Err(windows::core::Error::from_hresult(
                windows::Win32::Foundation::E_FAIL,
            )),
            Ok(id.clone()),
        ]);
        assert_eq!(result.ids, [id]);
        assert!(result.unreadable);
    }

    #[test]
    fn duplicates_are_reported_once() {
        let id = HSTRING::from("display");
        let result = collect_ids([Ok(id.clone()), Ok(id.clone())]);
        assert_eq!(result.ids, [id]);
        assert!(!result.unreadable);
    }

    #[test]
    fn two_monitors_survive_48_shuffles_and_disconnect() -> Result<()> {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("confecci-cycle-{}", rand::random::<u64>()));
        let cache = Cache::open(dir.clone())?;
        let a = HSTRING::from("a");
        let b = HSTRING::from("b");
        let list = collect_ids([Ok(a.clone()), Ok(b.clone()), Ok(HSTRING::new())]);
        let mut current = [PathBuf::new(), PathBuf::new()];
        let mut last = [0u8; 2];
        for round in 1..=48 {
            let connected = if (20..35).contains(&round) { 1 } else { 2 };
            for index in 0..connected {
                let paths = verified_paths(&list, &list, connected as i32, |id| {
                    let i = usize::from(id == &b);
                    Ok((i < connected, current[i].clone()))
                })?;
                let new = cache.save(Some(&paths), |mut file| {
                    use std::io::Write;
                    file.write_all(&[round])?;
                    Ok(())
                })?;
                for (i, path) in current.iter().enumerate() {
                    if last[i] != 0 {
                        assert_eq!(fs::read(path)?, [last[i]]);
                    }
                }
                current[index] = new;
                last[index] = round;
            }
        }
        assert_eq!(fs::read_dir(&dir)?.count(), 33);
        let changed = collect_ids([Ok(a)]);
        assert!(verified_paths(&list, &changed, 1, |_| unreachable!()).is_err());
        drop(cache);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
