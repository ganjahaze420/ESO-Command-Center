# ESO Command Center

**Development branch · 1.0 Release Candidate 1 · Linux and Windows**

[RC1 changes and recovery guide](RELEASE-NOTES.md) · [Offline help](packaging/Offline.txt)

This branch prepares RC1. The public download below remains on Beta 19 until a separate publication decision.

ESO Command Center is an offline desktop companion for The Elder Scrolls Online. Plan your next session, compare builds and keep your notes, tests and gold ledger together. Saves stay on your computer. The app requires no account and has no ads or analytics.

## Join the open beta

Anyone can download and test Beta 19. No invitation or GitHub account is needed to download the app.

**[Download Beta 19](https://github.com/ganjahaze420/ESO-Command-Center/releases/tag/v1.0.0-beta.19)** · [Installation and testing guide](docs/Open-beta.md) · [Report a bug](https://github.com/ganjahaze420/ESO-Command-Center/issues/new?template=bug-report.yml)

**Platform support** — Starting with Beta 11, we build and test Linux AMD64 and Windows x64 only. Earlier macOS previews remain in the release history and will receive no further updates.

Choose the ZIP for your computer under **Assets**. The Linux ZIP contains a Debian package. Extract both ZIP layers on Windows.

**Upgrading from an earlier beta?** Close older copies after making a password-protected backup in Settings. Keep the original and its password until you verify the restore. See the [storage and recovery guide](docs/Beta-10-testing.md).

## New in Beta 19

- **Companion banners** include eight weapon designs for each of eight companions. Automatic follows the active build. Fixed keeps a chosen design. Custom uses a local image with crop controls. Minimal keeps the live details visible without artwork.
- **Player and Companion** show featured profiles and links to recent reports. Companion test history highlights role-specific results and a short note preview.
- **Dashboard and navigation** have grouped destinations, reset rings, refreshed widgets and clearer progress indicators across seven themes.
- **Economy** lets you compare categories using bars or a doughnut chart. Switch between spending and income to review the filtered ledger.
- **Sound effects** include new cues for tasks, goals, achievements, reminders and gold transactions.

[Beta 19 testing guide](docs/Beta-19-testing.md) · [Changes](https://github.com/ganjahaze420/ESO-Command-Center/compare/v1.0.0-beta.15...v1.0.0-beta.19)

## What you can do

- Pin dailies, weeklies and long-term goals to the dashboard. Check off subtasks or hide them until you need them.
- Manage characters and companions, compare builds and record results with screenshots in the Testing Journal.
- Track trait research, achievements and gold. Reconcile repairs you have already paid for without deducting them twice.
- Write and format notes in the native editor. Customize the interface with seven themes.

## Feedback

[Search existing issues](https://github.com/ganjahaze420/ESO-Command-Center/issues) before opening a report. Include your operating system, app version and steps to reproduce the problem. Reports are public. Leave out save files, backup ZIPs and personal information.

## Build and license

See the [release notes](RELEASE-NOTES.md), [build instructions](BUILDING.md) and [GNU General Public License v3.0](LICENSE).

## Credits

[Ganja Haze](https://github.com/ganjahaze420) created and led the project, chose the features, directed the interface design and tested the app on Linux Mint and Windows.

**ChatGPT and Codex by OpenAI** generated the original application code and automated tests under Ganja Haze’s direction. The app uses Rust, Iced and other third-party components. See [full credits](CREDITS.md).

ESO Command Center is an unofficial companion app. It is not affiliated with or endorsed by ZeniMax Online Studios or Bethesda Softworks.
