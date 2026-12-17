# Confecci 0.1.0 � Windows x64

Extract the entire ZIP into a permanent, writable folder in your user account. Keep both executables together. No installer or administrator account is required. Use a normal interactive Windows 10 (1703+) or Windows 11 session.

## First run

1. Copy at least one PNG, JPG, JPEG or WebP into the extracted `assets` folder. Only files directly inside that folder are read.
2. Open PowerShell in the extracted folder. Run the following commands to list your displays, write a preview, then simulate a shuffle without applying it.

```powershell
.\confecci.exe monitors
.\confecci.exe preview --width 1920 --height 1080 --seed 42 --output first.png
.\confecci.exe shuffle --dry-run --seed 42
```

3. Open `first.png`. Choose another output name for future previews. To change your desktop, run `.\confecci.exe shuffle`.

The starter config chooses one or two images per screen and shares a background color. Edit `confecci.toml` to adjust the palette, counts, rotations and weights. The copy in `examples` is a reset template with its own relative path.

## Optional automatic changes

If upgrading, first check `schedule-status` and note your previous interval and config path. Keep your existing personal config and assets. Run the following from the final installation folder, substituting your own path and interval. This also replaces an earlier console task.

```powershell
.\confecci.exe schedule --config .\confecci.toml --interval-minutes 60
.\confecci.exe schedule-status
```

The action should point to `confecci-silent.exe`. The launcher takes a config path and is intended for Task Scheduler. The first run occurs after one interval. Both processes exit after each shuffle. Failures go to `%LOCALAPPDATA%\Confecci\schedule.log` (64 KiB maximum). A nonzero last result indicates the task needs attention or has yet to run.

To stop automatic changes run `.\confecci.exe unschedule` before moving or removing the folder. Restore another wallpaper through Windows Settings before deleting the wallpaper cache in `%LOCALAPPDATA%\Confecci\wallpapers`.

## Candidate validation

For a quick check use a one-minute interval, observe two runs without a console flash, confirm the last result is zero and verify neither process stays running. Restore your preferred interval afterward. For a two-display stress test, run 18 shuffles and check both screens and the 32-PNG cache limit. Disconnect and reconnect the external display between runs. Record your previous wallpaper settings before testing.
