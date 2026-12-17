# Confecci

Turn a folder of images into a different wallpaper for each monitor. Confecci picks a color, arranges your images, applies the result through Windows and exits.

[Quick start](#quick-start) | [Layout settings](docs/configuration.md) | [Windows guide](docs/windows.md) | [MIT code license](LICENSE)

| Compact | Balanced |
| :--- | :--- |
| ![Two portraits in matching bear costumes grouped in the lower right on deep green](docs/compact.png) | ![Two portraits on opposite corners of a dark violet background](docs/balanced.png) |
| Keep the middle of the desktop clear. | Spread images across the screen at different heights. |

Both previews were rendered by Confecci at 800 x 450. The [example photographs](docs/MEDIA.md) are excluded from the code license.

## Quick start

**Building from source?** Install stable Rust and run `cargo build --release --locked` in the repository root. In PowerShell, prepare a local folder and config once.

```powershell
New-Item -ItemType Directory -Force assets
(Get-Content examples/procedural.toml -Raw).Replace('../assets', './assets') |
    Out-File -Encoding ascii -NoClobber confecci.toml
$app = ".\target\release\confecci.exe"
```

**Using the Windows x64 ZIP?** Extract it to a writable folder, keep both executables together and set `$app = ".\confecci.exe"` in PowerShell there. The package includes a starter config and an empty `assets` folder. See [setup and upgrades](SETUP.md).

Put at least one PNG, JPEG or WebP directly in `assets`. Try a transparent cutout to let the background show through.

```powershell
& $app preview --width 1920 --height 1080 --seed 42 --output first.png
& $app monitors
& $app shuffle --dry-run --seed 42
```

Open `first.png`. To try another composition, change the seed and filename. Omit the seed to get a fresh one. Confecci prints it so you can repeat a result with the same inputs and build.

> [!IMPORTANT]
> The commands above leave your desktop alone. Run `& $app shuffle --seed 42` when you want to apply a wallpaper to every attached display.

## Make it yours

In `confecci.toml`, edit the existing sections. For two screens with the same background color and independently arranged photos, set `shared_palette = true` under `[monitors]`.

| Setting | What it changes |
| --- | --- |
| `background.palette` | The pool of hex colors. Try `["#000000", "#29283C", "#173C35"]`. |
| `layout.weights` | Relative chances of a solo image, compact pair, loose group or balanced arrangement. |
| `layout.rotation_degrees` | Maximum tilt. Set it to zero to keep photos upright. |
| `assets.min_count` / `assets.max_count` | How many images can appear. Set both to 2 to always use a pair. |

To keep a particular photo visible in full, add a rule using its exact filename.

```toml
[assets.metadata."portrait.png"]
overlap = "never"
```

See the [TOML reference](docs/configuration.md) for margins, scale, solo eligibility, fallback behavior and the corner, center and scatter modes.

## Change wallpapers automatically

Scheduling is optional. Register a task once from the folder where the executables will stay.

```powershell
& $app schedule --interval-minutes 60
& $app schedule-status
```

Run `& $app unschedule` to stop future changes. Windows starts the silent launcher only while you're signed in. The launcher waits for one shuffle and exits. If a run fails, check `%LOCALAPPDATA%\Confecci\schedule.log`.

## Performance and platforms

The renderer works locally on the CPU. The Windows x64 CLI measured **2.15 MiB**. Across five preview runs per resolution, median times were **163 ms at 1080p** and **224 ms at 4K**. See the [architecture and measurement notes](docs/windows.md#architecture) for memory use, test conditions and the 32-image cache.

Windows supports the full CLI. On Linux, use `cargo run --release --locked -- preview --config examples/procedural.toml --width 1920 --height 1080` to render a PNG.

