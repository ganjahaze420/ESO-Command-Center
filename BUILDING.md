# ESO Command Center · Beta and release candidate builds

The open beta uses one Rust and Iced project for Linux x86-64 and Windows x64. The platform is selected at compile time. For ready-to-run downloads, see the [open beta guide](docs/Open-beta.md).

## Run locally

Use a current stable Rust toolchain (tested with 1.95.0). On Linux Mint install the build tools, pkg-config and the PulseAudio client library including libpulse-simple.so.0. On Windows use the Rust MSVC toolchain and Visual Studio C++ Build Tools with the Windows SDK.

Run these commands in the directory containing Cargo.toml.

```sh
cargo test --locked
cargo build --release --locked
```

Cargo needs access to dependencies on the first build. Once they are cached, add --offline. The installed application needs no Rust toolchain. The Linux executable is target/release/eso-command-center-native. On Windows it is target/release/eso-command-center-native.exe.

To build the Debian package on x86-64 Linux with cached dependencies, run the following command.

```sh
bash packaging/build-deb.sh
```

The Windows preview is a portable EXE. Include packaging/ThirdParty.txt, packaging/Font-Licenses.txt, packaging/Dictionary-notices.txt and packaging/Windows-notices.txt when preparing a test bundle. Review dependency licenses and asset rights before distribution.

## Where to make changes

- Shared features live in src, including src/ui, src/notes and src/tasks.rs.
- src/platform contains file permissions, locking and atomic save operations for each system.
- src/sounds/instruments.rs synthesizes the same sounds on all platforms. Linux uses PulseAudio and Windows uses WinMM.
- src/offline.rs includes the Linux IPv4 and IPv6 socket filter. Windows does not use this Linux filter.
- vendor/iced_glyphon includes the local Cargo dependency override and its license files.

## Local data

| Platform | Default workspace folder |
| --- | --- |
| Linux | `~/.local/share/eso-command-center-native/` or `$XDG_DATA_HOME/eso-command-center-native/` |
| Windows | `%LOCALAPPDATA%\eso-command-center-native\` |

Create a password-protected backup from Settings → Backups and recovery before testing an update. Keep backups and workspaces out of Git.

See [the open beta guide](docs/Open-beta.md) for a short test plan. The files in docs about earlier releases describe those versions only.

The three local font families are embedded at compile time from assets/fonts. Their upstream notices and SIL Open Font License texts are in packaging/Font-Licenses.txt. No font installation or download is needed.

## Packaging

The Linux package uses cups-client for printing to the default print queue. The bundled US English dictionary is derived from the en_US Hunspell SCOWL word list with extra game terms. See packaging/Dictionary-notices.txt. The prebuilt dictionary is included in assets and requires no installation.

For the Windows GNU cross-build with MinGW installed, embed the Explorer icon using the following commands from the project root. The application also loads the transparent PNG as its window icon when it opens.

```sh
mkdir -p target
x86_64-w64-mingw32-windres --preprocessor=/usr/bin/cpp -i packaging/app.rc -o target/icon.o -O coff
cargo rustc --locked --release --target x86_64-pc-windows-gnu --bin eso-command-center-native -- -C link-arg="$PWD/target/icon.o"
```

## Automated builds

[Beta builds](.github/workflows/beta-builds.yml) runs tests and Clippy on Ubuntu and Windows. Each job uploads one package and a checksum file. Published downloads retain the outer artifact ZIP.

The Windows MSVC job embeds the Explorer icon using the Windows SDK resource compiler and checks the finished ZIP with `packaging/check-icon.py`. A plain Cargo build omits this resource.

## Publishing a signed prerelease

The existing Beta builds workflow accepts beta.N and rc.N prerelease versions. A draft branch build only creates test artifacts. The manual publication step is separate.

Update Cargo.toml, Cargo.lock, platform build numbers, bundled help, release notes and download links for a new version. On main, run **Actions → Beta builds → Run workflow** with the publication option checked. Pushes and pull requests only build and test.

Regular publication requires both builds, Clippy correctness checks and the [dependency policy](docs/Beta-9.md). If the build commit is unsigned, GitHub Actions creates a signed child commit with the identical Git tree. The release tag points to the verified commit. The publisher checks the signature, source archives and package checksums before publishing. Existing tags cannot be overwritten. The signature identifies the release commit. It does not sign the EXE.

## Beta publishing and retry

Run `python3 packaging/test_publish.py` locally from the repository root with Python 3.11 or later. These tests use simulated GitHub responses, without a token or network requests.

Publishing requires an explicit **Beta builds** workflow dispatch on main with **publish** selected. Regular pushes and pull requests only test and build. Only the publishing job requests write access. Review the current version, release notes and commit before dispatch. Keep the manual option off for test runs.

After an interruption, re-run the failed publishing job in the original run while main and the original artifacts are unchanged. The job verifies the signed commit, tree, tag, both source archives, release notes and asset digests. It reuses matching draft assets and uploads only those missing. A different build, changed draft, conflicting asset, missing tag for an existing draft or a public release stops the job. Investigate a mismatch before retrying. Never move a published tag or overwrite public downloads. If the last step was interrupted, check whether the release is already public.

## Beta 10 dependency review

The lockfile retains these paths while the backup changes are tested. A lockfile entry can be platform-specific. Confirm active features on the target with `cargo tree --locked -i crate@version` and review all targets with `--target all`.

| Locked dependencies | Where they enter and what to review |
| --- | --- |
| chrono 0.4.46 and chrono-tz 0.10.4 | Direct. Keep both until a replacement preserves stored zone names, historical daylight saving rules, reset countdowns and research reminders. Run the cycles tests and long-term recovery fixture together. |
| fxhash 0.2.1 | scraper → selectors. Review an HTML parser upgrade alongside Notes import and malformed document tests. |
| instant 0.1.13 and pin-utils 0.1.0 | iced → iced_futures → wasm-timer, including parking_lot for instant. Check target selection before replacing desktop dependencies. |
| paste 1.0.15 | iced → iced_renderer → iced_wgpu → wgpu → wgpu-hal → metal. Transitive platform dependency in the lockfile. |
| rustybuzz 0.14.1 and ttf-parser 0.20.0, 0.21.1, 0.25.1 | Multiple font paths including iced_graphics → cosmic-text. Review the vendored iced_glyphon patch, font shaping, editor selection, printing and PDF output before an Iced migration. |
| zbus_names 3.0.0, zvariant 4.2.0 and zvariant_derive 4.2.0 | iced_core → dark-light → zbus. Verify Linux desktop integration and dialogs together when upgrading. |

Run the dependency policy job after lockfile updates. Preserve the lockfile and report applicable warnings until reviewed. Treat maintenance warnings separately from confirmed vulnerabilities. Avoid a bulk GUI or time library upgrade in the same change as storage migration.

The backup module separates archive validation, workspace limits, interrupted import recovery, interface actions and regression fixtures. Keep the public backup entry points stable and check Notes editor behavior separately from storage changes.
