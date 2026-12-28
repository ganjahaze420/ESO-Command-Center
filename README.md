# ESO Command Center

**Open beta · Beta 14 · Linux and Windows**

ESO Command Center is an offline desktop companion for The Elder Scrolls Online. Plan your next session, compare builds and keep your notes, tests and gold ledger together. Saves stay on your computer. The app requires no account and has no ads or analytics.

## Join the open beta

Anyone can download and test Beta 14. No invitation or GitHub account is needed to download the app.

**[Download Beta 14](https://github.com/ganjahaze420/ESO-Command-Center/releases/tag/v1.0.0-beta.14)** · [Installation and testing guide](docs/Open-beta.md) · [Report a bug](https://github.com/ganjahaze420/ESO-Command-Center/issues/new?template=bug-report.yml)

**Platform support** — Starting with Beta 11, we build and test Linux AMD64 and Windows x64 only. Earlier macOS previews remain in the release history and will receive no further updates.

Choose the ZIP for your computer under **Assets**. The Linux ZIP contains a Debian package. Extract both ZIP layers on Windows.

**Upgrading from an earlier beta?** Close older copies after making a password-protected backup in Settings. Keep the original and its password until you verify the restore. See the [storage and recovery guide](docs/Beta-10-testing.md).

## New in Beta 14

- Open **Player** for characters, builds and Player Tests. Open **Companion** for the roster, builds, routines and Companion Tests. Each dashboard has large buttons with icons and counts.
- **Companion Dailies** also has a direct shortcut. Pin individual activities to the Dashboard and switch between Open and Completed. Daily resets keep the pins.
- **Companion Tests** has its own history and search. Choose what to measure, rate behavior and reactions from menus, and write encounter notes in a larger editor. Extra conditions and custom gear expand on demand.
- **Economy** shows filtered income, expenses and net profit under your balances. Switch the category chart between spending and income, or minimize it and choose Show to bring it back.
- **My checklist** shows a count of overdue tasks. A subtle highlight pulses behind the count until you open the checklist.
- Removed an unused system theme detector and its flagged D-Bus dependency. Your selected app theme still applies.

[Beta 14 testing guide](docs/Beta-14-testing.md) · [Changes](https://github.com/ganjahaze420/ESO-Command-Center/pull/64)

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
