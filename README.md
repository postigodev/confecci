# Confecci

Confecci generates static wallpapers from local images and a color palette. `preview` writes one PNG without changing the desktop. On Windows, `shuffle` applies one wallpaper per monitor. Rendering runs on the CPU and exits after each invocation.

| Balanced | Compact |
| --- | --- |
| ![Blue preview with a flower and rings on a diagonal](docs/balanced.png) | ![Cream preview with both shapes grouped near the lower right](docs/compact.png) |

These are actual 640 x 360 previews with synthetic transparent inputs, enlarged scales and different palettes.

## Portable Windows x64

Extract the ZIP into a writable folder. Keep both executables together. Copy your PNG, JPEG or WebP files into `assets`, then run PowerShell from the extracted folder.

```powershell
.\confecci.exe preview --width 1920 --height 1080 --seed 42
.\confecci.exe monitors
.\confecci.exe shuffle --dry-run --seed 42
.\confecci.exe shuffle --seed 42
```

Only the last command applies wallpapers. The included `confecci.toml` accepts a single image. See [SETUP.md](SETUP.md) for scheduling and upgrades.

## Build from source

Use stable Rust (tested with 1.92). From the repository root, put at least two PNG, JPEG or WebP files in `assets/` (create it if needed). Then run:

```sh
cargo run --release --locked -- preview --config examples/confecci.toml --width 1920 --height 1080 --seed 42 --output preview.png
```

Omit `--seed` for a fresh composition. The CLI prints the seed for replay. Keep the same build, dimensions, settings, filenames and file contents for reproducible output. Choose a new output path for each preview. Existing files are protected. Keep outputs outside the input folder.

## Configuration

Edit [examples/confecci.toml](examples/confecci.toml) or pass another TOML file with `--config` (default `confecci.toml`). Unknown fields are rejected.

- **background.palette** contains one or more quoted `#RRGGBB` colors. One entry is drawn per preview.
- **assets.directory** resolves relative to the TOML file. Only regular files in that directory are considered. Names are sorted before sampling without replacement. Counts must satisfy `1 <= min_count <= max_count <= 64`. The maximum is capped at the number available. Too few files or a corrupt selected image stops generation.
- **layout.mode** accepts `procedural`, `corner`, `center` or `scatter`. Corner packs from `top-left`, `top-right`, `bottom-left` or `bottom-right` (default anchor). Center aligns the group's bounding box to the canvas center.
- **layout.margin** is a fraction of the shorter canvas side in [0, 0.5). **min_scale** and **max_scale** specify the target longest asset side as a fraction of that same dimension in (0, 1]. Images shrink further when needed to fit their cells. Aspect ratios are rounded to whole pixels.
- **layout.allow_overlap** defaults to false. When enabled, adjacent images in a cluster overlap by about one eighth of the preceding image's width. Scatter samples the entire inset canvas when enabled and uses separate grid cells otherwise.

Canvas and input images are limited to 16,384 pixels per side and 40 million pixels each. Images are decoded one at a time. Alpha is premultiplied for resizing and composited onto the opaque background. Output defaults to `preview.png`.

## Procedural compositions

```sh
cargo run --release --locked -- preview --config examples/procedural.toml --width 1920 --height 1080 --seed 42 --output preview-42.png
```

The [procedural example](examples/procedural.toml) uses one or two images. Set relative integer weights in `[layout.weights]`. Defaults are solo 20, compact 35, loose 25 and balanced 20. To isolate a style, set its weight to 1 and all others to 0.

- **Solo** places one eligible image near the anchor.
- **Compact** packs rows near the anchor with slight vertical offsets and optional partial overlap.
- **Loose** opens gaps and staggers the images vertically.
- **Balanced** uses horizontal, diagonal, opposite-corner and asymmetric pairs. Larger groups use a jittered grid across the canvas.

Set `layout.rotation_degrees` to the maximum absolute angle (0-180, default 0). Cluster rotations favor outward tilts. Solo and balanced draw independently. Rotations use bilinear interpolation on premultiplied pixels.

Optional filename rules work across all modes. Match the exact filename and extension:

```toml
[assets.metadata."portrait.png"]
overlap = "never"
solo = false

[assets.metadata."texture.webp"]
overlap = "prefer"
```

Defaults are `overlap = "allow"` and `solo = true`. Global `allow_overlap = false` and either image's `never` take precedence over `prefer`. Bounds include transparent pixels. Legacy layouts disable overlap for the group if any selected image forbids it.

Only feasible archetypes enter the draw. If all feasible weights are zero, Confecci falls back to compact for a group or solo for one eligible image. Impossible count or eligibility constraints return an error. After at most 16 geometry attempts, a group can fall back to an unrotated layout within the margins. Keep the seed and input files fixed to replay the result.

## Windows desktop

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

### Optional scheduling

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

### Cache and failures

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

### Manual verification on Windows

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

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The rendering core and preview CLI remain platform independent. CI builds and tests on Windows and Linux. The disposable Windows runner also checks task registration and removal without applying a wallpaper.

Build the local ZIP on Windows x64 with `./scripts/package.ps1`. The script packages an explicit file list and never reads the developer's personal configuration or assets.
