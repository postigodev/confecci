# Confecci v0.1.0

Portable Windows x64 build. The executables are unsigned.

Confecci turns a folder of photos, cutouts or illustrations into static wallpapers. Generate a preview from a seed or let Windows change the wallpaper periodically while you are signed in.

- Choose solo, compact, loose or balanced arrangements with configurable weights, rotations and per-image overlap rules.
- Render each display at its own resolution with independent compositions and optional matching background colors.
- Schedule silent shuffles with a short-lived launcher, bounded error logging and protection against overlapping executions.
- Rotate up to 32 cached images while protecting current wallpapers. Empty monitor IDs no longer exhaust the cache when Windows confirms the connected displays.

## Verified on Windows

Manual testing completed 18 consecutive shuffles on two 1920 x 1080 monitors. All 36 wallpaper assignments succeeded, the 32-image cache rotated, and scheduled changes ran without opening a console window.

## Download and verify

Download `confecci-v0.1.0-windows-x64.zip` and its matching `.sha256` file. From PowerShell in the download folder, verify the archive before extracting it.

```powershell
$zip = 'confecci-v0.1.0-windows-x64.zip'
$expected = (Get-Content "$zip.sha256" -Raw).Split(' ')[0]
if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $expected) { throw 'Checksum mismatch' }
```

## Installation and upgrade

Extract both executables, add your images to `assets` and follow `SETUP.md`. For existing installations, preserve your own TOML and rerun `schedule` with your original interval to replace the previous console action.

## Known limitations

Windows desktop features require an interactive session. Virtual desktops and third-party wallpaper tools may hold references outside the shell's reported list. If display coverage cannot be verified, only unused cache slots are available. Rotated bounds include transparent pixels. There is no graphical editor.
