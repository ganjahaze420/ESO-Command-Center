# Open-source release notes for maintainers

## Audio provenance

The program generates nine mono PCM effects locally at 48 kHz. The instrument code in `src/sounds/instruments.rs` uses oscillators, damped resonances and seeded noise. `src/sounds.rs` applies the volume setting and `src/sounds/linux.rs` sends samples to the local PulseAudio interface. Windows uses `src/sounds/windows.rs` and WinMM. macOS uses `src/sounds/macos.rs` to play a temporary WAV with the system audio player. No third-party sample pack was identified. System audio libraries and third-party Rust components have their own licenses.

## Publishing the editor

The editor is part of ESO Command Center. The repository contains the [GNU General Public License v3.0](../LICENSE). See [credits and third-party notices](../CREDITS.md) for included libraries and assets. There is no separate editor release in this open beta.

The first step toward a standalone editor is to package the document model, editing commands, format import/export and paper widget from `src/notes`. Keep the host integration in `bridge.rs` with Command Center. Pass appearance colors, save paths, attachment handling and sound events through a small host interface. Give the standalone demo an independent data directory and generic templates. Test round trips, Unicode editing, undo, images, links and offline operation.

The shipped notice file `packaging/ThirdParty.txt` lists Iced 0.13.1 and pulldown-cmark 0.13.6 under MIT, scraper 0.24.0 and ego-tree 0.10.0 under ISC, and unicode-segmentation 1.14.0 under MIT or Apache-2.0. Check the actual dependency graph and retain applicable notices for each release. This list is a starting point for review. Check the icon, ESO branding, text, reference data and any other contributed assets separately. Keep personal workspaces, character portraits, screenshots from users and backups out of a public source release.

