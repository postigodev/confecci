# Release documentation implementation plan

> For agentic workers, use superpowers:executing-plans for inline execution.

**Goal** - Help a new user preview a wallpaper and understand distribution rights.
**Architecture** - Keep the README short. Link to configuration and desktop guides. Package notices alongside the binaries.
**Tech stack** - Markdown, Rust, TOML, PowerShell.

## Global constraints

Keep version 0.1.0 on the validation branch. No runtime changes, tag or release. Only reduced Compact and Balanced outputs may include personal imagery.

### Task 1 - Examples and documentation

- [x] Inspect existing examples and generate two 800 x 450 PNGs under docs using the release CLI with local input settings. Verify dimensions and PNG chunk types and view both images.
- [x] Rewrite README.md and extract docs/configuration.md and docs/windows.md. Link SETUP.md. Check every relative link against the working tree.
- [x] Document media exclusions in docs/MEDIA.md. Add CONTRIBUTING.md and CHANGELOG.md with the validation commands and candidate scope.

### Task 2 - License and distribution

- [x] Add LICENSE (MIT, 2026 Piero Postigo), THIRD_PARTY_NOTICES.txt and Cargo.toml metadata including `license = "MIT"`. Collect notices from `cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc` using the resolved license files.
- [x] Extend the explicit file list in scripts/package.ps1 with LICENSE and THIRD_PARTY_NOTICES.txt.
- [x] Run `cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `./scripts/package.ps1`. Expect all tests to pass, a matching SHA-256 digest and no personal assets in the ZIP.
- [x] Commit only the approved documents, previews and packaging changes to validation/v0.1.0-windows. Verify remote contents and unchanged main.
