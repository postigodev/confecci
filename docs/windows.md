# Windows desktop

Use a normal interactive Windows 10 (1703+) or Windows 11 session. Build with
`cargo build --release --locked`. Put the executable in a stable location before scheduling.
Paths below assume PowerShell at the repository root.

```powershell
$app = ".\target\release\confecci.exe"
& $app monitors
& $app shuffle --config examples/procedural.toml --seed 42 --dry-run
& $app shuffle --config examples/procedural.toml --seed 42
```

`monitors` and each shuffle query IDesktopWallpaper using per-monitor DPI awareness.
Only attached displays are rendered, one at a time. The dry run encodes PNGs to a
discard sink. The last command changes the desktop. Omit the seed for a fresh run.
Display order follows sorted Windows device paths. Each display uses the base seed
plus its zero-based position. Changing the connected set can change that ordering.
Selections are independent, so repeats are possible.

Append these optional sections to an older config to share a single color
and set the default interval. Existing files default to independent colors and 60 minutes.

```toml
[monitors]
shared_palette = true

[schedule]
interval_minutes = 60
```

## Optional scheduling

```powershell
& $app schedule-status
& $app schedule --config examples/procedural.toml --interval-minutes 60
& $app schedule-status
& $app unschedule
```

Only `schedule` registers or updates the current user's task. The CLI override
takes precedence over TOML (1-44,640 minutes). The first run is one interval later.
Registration uses the Windows PowerShell 5.1 Task Scheduler COM interface with
an interactive token and least privilege. No credentials are stored.
The task starts `confecci-silent.exe` with the absolute config path, including
on battery, only while logged in. This Windows-subsystem launcher runs the adjacent
CLI with `CREATE_NO_WINDOW`, waits and returns its exit code. On failure it records the
last 8 KiB of stderr in `%LOCALAPPDATA%\Confecci\schedule.log` with a Unix timestamp.
The log resets before exceeding 64 KiB. Logging is best effort and can include local paths.
Re-register older tasks once with `schedule` to switch to silent execution.
Task Scheduler skips overlapping launches and has a 30-minute
execution limit. Rerun `schedule` after moving files or changing the interval.
Other config edits take effect at the next shuffle. Removing the task keeps the current wallpaper.

## Cache and failures

Confecci uses 32 numbered PNG slots in `%LOCALAPPDATA%\Confecci\wallpapers` and
a file lock to serialize manual and scheduled shuffles. It reserves filenames
reported by Windows, including remembered displays, and paths assigned in the current run.
Empty device IDs are skipped. Before recycling a slot, Confecci checks that valid IDs
are stable, all wallpaper queries succeeded and the attached count matches Windows'
independent monitor count. When it cannot verify the list, it uses empty slots only. A full protected
cache causes an error. Keep personal files outside this directory. Other virtual
desktops and external wallpaper managers may have references Windows does not expose.
An error on one display is reported with its ID. Successful assignments remain in
place and the command exits with failure after attempting the other displays.

## Manual verification on Windows

1. Record your original wallpapers. Use Extend with two displays at different resolutions and scales (e.g. 100% and 150%). Check `monitors` against Display Settings, including portrait orientation and a display left of the primary.
2. Run the dry run twice with the same seed. Verify dimensions and seeds match and no wallpaper changes. Disconnect and reconnect a display between runs and check the list updates.
3. Apply the seeded shuffle. Check each cached PNG's dimensions and placement on its display. Repeat with the same seed and compare PNG hashes. Toggle `shared_palette` and check the background pixels and unchanged geometry. Check Windows virtual desktops separately.
4. In a test session, disconnect a display during generation. Check the error, the other display and the next shuffle. After more than 32 assignments, confirm the slot limit and that active files remain. Test concurrent launches and check the lock is released after exit.
5. If you want to test scheduling, check status first. On an account without an existing Confecci task, schedule a one-minute interval, inspect the task principal and IgnoreNew policy, wait for two runs, check the last result and verify no resident process. Run `unschedule`, confirm status and restore your original backgrounds in Settings.

## Architecture

1. The CLI reads TOML, resolves the input folder and sorts filenames. The Windows adapter queries device IDs and physical dimensions on every shuffle.
2. The planner selects an archetype and image set using the seed. It checks rotated bounds, margins and overlap policy before decoding the selected images one at a time.
3. The CPU renderer scales, rotates and composites premultiplied pixels. Preview encodes a PNG. Shuffle locks the cache, writes a PNG per display and calls `IDesktopWallpaper::SetWallpaper`.
4. Each invocation exits. Windows owns the static desktop and the optional timer.

## Local measurements

Windows x64 release build with Rust 1.92. Five separate CLI previews per size using seeds 42, 91, 17, 63 and 777, one or two images from a local collection of 30. Times include process startup and PNG writes. Peak working set was sampled every 2 ms. These figures exclude the scheduler and desktop API.

| Resolution | Median | Range | Highest observed working set |
| --- | ---: | ---: | ---: |
| 1920 x 1080 | 163 ms | 151-204 ms | 30.1 MiB |
| 3840 x 2160 | 224 ms | 167-264 ms | 58.9 MiB |

CLI size was 2,253,824 bytes and the launcher was 248,320 bytes. Image dimensions and compression affect time and memory.


