# ESO Command Center · Beta 7

This private beta uses one Rust and Iced project for Linux x86-64 and Windows x64. The same Cargo.toml and Cargo.lock build both versions. The platform is selected at compile time.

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
- src/sounds/instruments.rs synthesizes the same sounds on both systems. Linux uses PulseAudio and Windows uses WinMM.
- src/offline.rs includes the Linux IPv4 and IPv6 socket filter. Windows does not enforce this filter.
- vendor/iced_glyphon includes the local Cargo dependency override and its license files.

## Local data

Linux saves under ~/.local/share/eso-command-center-native by default. Windows uses %LOCALAPPDATA%\\eso-command-center-native. Create a full ZIP from Settings → Backups and recovery before testing an update. Backups include private content. Keep them outside the repository.

See [the closed beta guide](docs/Closed-beta.md) for a short test plan. The files in docs about earlier releases describe those versions only.

The three local font families are embedded at compile time from assets/fonts. Their upstream notices and SIL Open Font License texts are in packaging/Font-Licenses.txt. No font installation or download is needed.

## Beta 6 packaging

The Linux package uses cups-client for printing to the default print queue. The bundled US English dictionary is derived from the en_US Hunspell SCOWL word list with extra game terms. See packaging/Dictionary-notices.txt. The prebuilt dictionary is included in assets and requires no installation.

For the Windows GNU cross-build with MinGW installed, embed the Explorer icon using the following commands from the project root. The application also loads the transparent PNG as its window icon on both platforms.

```sh
mkdir -p target
x86_64-w64-mingw32-windres --preprocessor=/usr/bin/cpp -i packaging/app.rc -o target/icon.o -O coff
cargo rustc --locked --release --target x86_64-pc-windows-gnu --bin eso-command-center-native -- -C link-arg="$PWD/target/icon.o"
```

## macOS preview

Beta 7 introduces macOS-specific save handling, sound playback, printing and Command-key shortcuts. Native compilation, installer generation and runtime testing on macOS remain to be verified. Do not treat the preview as a validated release.
