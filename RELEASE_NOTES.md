# Confecci v0.1.0

Draft for manual validation. The Windows x64 ZIP is portable and unsigned.

Confecci turns a folder of photos, cutouts or illustrations into static wallpapers. Generate a preview from a seed or let Windows change the wallpaper periodically while you are signed in.

- Choose solo, compact, loose or balanced arrangements with configurable weights, rotations and per-image overlap rules.
- Render each display at its own resolution with independent compositions and optional matching background colors.
- Schedule silent shuffles with a short-lived launcher, bounded error logging and protection against overlapping executions.
- Rotate up to 32 cached images while protecting current wallpapers. Empty monitor IDs no longer exhaust the cache when Windows confirms the connected displays.

## Installation and upgrade

Extract both executables, add your images to `assets` and follow `SETUP.md`. For existing installations, preserve your own TOML and rerun `schedule` with your original interval to replace the previous console action.

## Known limitations

Windows desktop features require an interactive session. Virtual desktops and third-party wallpaper tools may hold references outside the shell's reported list. If display coverage cannot be verified, only unused cache slots are available. Rotated bounds include transparent pixels. There is no graphical editor.
