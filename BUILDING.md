# ESO Command Center · Open beta 9

The open beta uses one Rust and Iced project for Linux x86-64, Windows x64 and both Mac architectures. The platform is selected at compile time. For ready-to-run downloads, see the [open beta guide](docs/Open-beta.md).

## Run locally

Use a current stable Rust toolchain (tested with 1.95.0). On Linux Mint install the build tools, pkg-config and the PulseAudio client library including libpulse-simple.so.0. On Windows use the Rust MSVC toolchain and Visual Studio C++ Build Tools with the Windows SDK. On macOS install Xcode Command Line Tools and Rust for your processor.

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
- src/sounds/instruments.rs synthesizes the same sounds on all platforms. Linux uses PulseAudio, Windows uses WinMM and macOS uses the system audio player.
- src/offline.rs includes the Linux IPv4 and IPv6 socket filter. Windows and macOS do not use this Linux filter.
- vendor/iced_glyphon includes the local Cargo dependency override and its license files.

## Local data

| Platform | Default workspace folder |
| --- | --- |
| Linux | `~/.local/share/eso-command-center-native/` or `$XDG_DATA_HOME/eso-command-center-native/` |
| Windows | `%LOCALAPPDATA%\eso-command-center-native\` |
| macOS | `~/Library/Application Support/eso-command-center-native/` |

Create a full ZIP from Settings → Backups and recovery before testing an update. Keep backups and workspaces out of Git.

See [the open beta guide](docs/Open-beta.md) for a short test plan. The files in docs about earlier releases describe those versions only.

The three local font families are embedded at compile time from assets/fonts. Their upstream notices and SIL Open Font License texts are in packaging/Font-Licenses.txt. No font installation or download is needed.

## Beta 9 packaging

The Linux package uses cups-client for printing to the default print queue. The bundled US English dictionary is derived from the en_US Hunspell SCOWL word list with extra game terms. See packaging/Dictionary-notices.txt. The prebuilt dictionary is included in assets and requires no installation.

For the Windows GNU cross-build with MinGW installed, embed the Explorer icon using the following commands from the project root. The application also loads the transparent PNG as its window icon when it opens.

```sh
mkdir -p target
x86_64-w64-mingw32-windres --preprocessor=/usr/bin/cpp -i packaging/app.rc -o target/icon.o -O coff
cargo rustc --locked --release --target x86_64-pc-windows-gnu --bin eso-command-center-native -- -C link-arg="$PWD/target/icon.o"
```

## Automated builds

[Beta builds](.github/workflows/beta-builds.yml) tests on Ubuntu, Windows, Intel Mac and Apple silicon and builds four release packages. Each job uploads a package and checksum file. GitHub wraps these files in an artifact ZIP. The published Beta 9 downloads retain that outer ZIP.

To reproduce Beta 9, check out `v1.0.0-beta.9` or extract one of its GitHub source archives. The four release packages come from that commit. Keep published tags fixed and issue a new version for future updates.

The Windows MSVC job compiles `packaging/app.rc` with the Windows SDK resource compiler and passes the resulting resource to the linker. A plain Cargo build omits the Explorer resource. The macOS jobs use `packaging/macos-icon.sh` to create Compass.icns and set CFBundleIconFile in Info.plist. Both platforms run `packaging/check-icon.py` on the finished application ZIP. Intel builds use `macos-26-intel` and Apple silicon builds use `macos-26`. Both run native tests and Clippy and verify the packaged binary architecture with `lipo` before upload. Keep an Intel target build using the two-architecture script below as a fallback when Intel hosts retire. Record desktop smoke tests separately from CI.

## macOS preview

The published Mac artifacts are separate unsigned application ZIPs. To build a universal disk image on a Mac with both Rust targets installed, use the separate [Desktop beta workflow](.github/workflows/beta.yml) or run the following from the project root.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo test --locked
bash packaging/build-macos.sh
```

The script combines both binaries, applies an ad hoc signature, runs the offline diagnostic and verifies the disk image under `dist/`. This optional DMG is separate from the published ZIPs. Test launch, printing, playback, backups, shortcuts and full-screen exit on actual Mac desktops.

## Publishing a signed beta

Update Cargo.toml, Cargo.lock, platform build numbers, bundled help, release notes and download links for a new version. On main, run **Actions → Beta builds → Run workflow** with the publication option checked. The Beta 9 release push has a one-time publication condition tied to its parent and exact message. Other pushes and pull requests only build and test.

Publication requires all four builds, Clippy correctness checks and the [dependency policy](docs/Beta-9.md). If the build commit is unsigned, GitHub Actions creates a signed child commit with the identical Git tree. The release tag points to the verified commit. The publisher checks the signature, source archives and package checksums before publishing. Existing tags cannot be overwritten. The signature identifies the release commit. It does not sign the EXE or notarize a Mac app.

## Beta publishing and retry

Run `python3 packaging/test_publish.py` locally from the repository root with Python 3.11 or later. These tests use simulated GitHub responses, without a token or network requests.

Publishing requires an explicit **Beta builds** workflow dispatch on main with **publish** selected. Regular pushes and pull requests only test and build. Only the publishing job requests write access. Review the current version, release notes and commit before dispatch. Keep the manual option off for test runs.

After an interruption, re-run the failed publishing job in the original run while main and the original artifacts are unchanged. The job verifies the signed commit, tree, tag, both source archives, release notes and asset digests. It reuses matching draft assets and uploads only those missing. A different build, changed draft, conflicting asset, missing tag for an existing draft or a public release stops the job. Investigate a mismatch before retrying. Never move a published tag or overwrite public downloads. If the last step was interrupted, check whether the release is already public.
