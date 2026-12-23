# ESO Command Center

**Open beta · Beta 10 · Linux, Windows and Intel Mac**

ESO Command Center is an offline desktop companion for The Elder Scrolls Online. Plan your next session, compare builds and keep your notes, tests and gold ledger together. Saves stay on your computer. The app requires no account and has no ads or analytics.

## Join the open beta

Anyone can download and test Beta 10. No invitation or GitHub account is needed to download the app.

**[Download Beta 10](https://github.com/ganjahaze420/ESO-Command-Center/releases/tag/v1.0.0-beta.10)** · [Installation and testing guide](docs/Open-beta.md) · [Report a bug](https://github.com/ganjahaze420/ESO-Command-Center/issues/new?template=bug-report.yml)

**Apple silicon** — Use [Beta 9 for Mac ARM64](https://github.com/ganjahaze420/ESO-Command-Center/releases/download/v1.0.0-beta.9/ESO-Command-Center-macos-arm64.zip) until [native testing](https://github.com/ganjahaze420/ESO-Command-Center/issues/19) is complete. Keep a Beta 9 backup. Beta 9 cannot restore shared attachment references created in Beta 10.

Choose the ZIP for your computer under **Assets**. The Linux ZIP contains a Debian package. Extract both ZIP layers on Windows and macOS. Mac users should choose Apple silicon or Intel. The Mac builds are unsigned previews.

**Upgrading from Beta 9?** Close older copies after making a password-protected backup in Settings. Keep the original and its password until you verify the restore. See the [Beta 10 storage and testing guide](docs/Beta-10-testing.md).

## New in Beta 10

The [Beta 10 testing guide](docs/Beta-10-testing.md) covers encrypted backup exports, the optional application password and storage cleanup. Use a disposable profile when testing deletion or recovery. See the [release tracker](https://github.com/ganjahaze420/ESO-Command-Center/issues/21) for verification status.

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
