# ESO Command Center open beta

Beta 10 is available for Linux, Windows and Intel Mac. Apple silicon users should stay on Beta 9 while native testing is pending.

Read the [storage and testing guide](Beta-10-testing.md) before trying recovery or deletion. Keep an original Beta 9 backup. Beta 9 cannot restore newer backups containing shared attachment references.

## Choose your download

Open [Beta 10 on GitHub](https://github.com/ganjahaze420/ESO-Command-Center/releases/tag/v1.0.0-beta.10) and expand **Assets**, or choose a download below. The two automatically generated source archives are for developers.

| Your computer | Download | Installation |
| --- | --- | --- |
| Linux Mint or Ubuntu on Intel or AMD 64-bit | [Linux AMD64 ZIP](https://github.com/ganjahaze420/ESO-Command-Center/releases/download/v1.0.0-beta.10/ESO-Command-Center-linux-amd64.zip) | Extract the ZIP, open the DEB with the package installer and launch ESO Command Center from the Games menu. |
| Windows x64 | [Windows x64 ZIP](https://github.com/ganjahaze420/ESO-Command-Center/releases/download/v1.0.0-beta.10/ESO-Command-Center-windows-x64.zip) | Extract the download, then extract the application ZIP inside it. Run `eso-command-center-native.exe` from the extracted folder. |
| Mac with Apple silicon | [Beta 9 Mac ARM64 ZIP](https://github.com/ganjahaze420/ESO-Command-Center/releases/download/v1.0.0-beta.9/ESO-Command-Center-macos-arm64.zip) | Extract both ZIPs and move ESO Command Center.app to Applications. |
| Mac with an Intel processor | [Mac Intel ZIP](https://github.com/ganjahaze420/ESO-Command-Center/releases/download/v1.0.0-beta.10/ESO-Command-Center-macos-intel.zip) | Extract both ZIPs and move ESO Command Center.app to Applications. |

On a Mac, open **Apple menu → About This Mac**. Choose ARM64 for an Apple M-series chip or Intel for an Intel processor. The Mac builds are unsigned previews. If your system blocks a launch, keep security protections enabled and report the warning.

## Protect your data

Before upgrading, use **Settings → Backups and recovery → Create Backup**. Store the ZIP privately outside the app folder. Close the old version before starting the new one. An existing workspace can reappear after reinstalling because saves are stored separately. See [local data locations](../BUILDING.md#local-data).

Use a disposable workspace for restore tests. A restore replaces current records. Never test on the only copy of your data.

## Upgrading from an earlier beta

Back up your data and close the app first. On Linux, extract the ZIP and open the new DEB in the package installer. From a terminal in the extracted folder you can also run `sudo apt install ./eso-command-center-native_1.0.0-beta.10_amd64.deb`. On Windows, extract the portable app into a fresh folder and launch the new EXE. On Mac, replace the older app in Applications. Check the chip in About This Mac before choosing a download.

## Try Beta 10

- Try the optional app password in a disposable workspace. It starts off and is separate from your backup password. Check that opening the app prompts after enabling it.

- Save preferences with hardware acceleration off. Restart, check scrolling, images and text, then re-enable it and restart.
- Create a [password-protected backup](Beta-10-testing.md) of disposable records with a picture and a journal attachment. Try Cancel and an incorrect password, then restore with the correct password and verify both files. Try importing an older ZIP too.
- Export a long note with accents, checklists and pictures. Search the PDF and copy a sentence across a line break. Select text, choose **Save selection as PDF** and confirm surrounding text is absent. Cancel at the print confirmation before sending anything.
- **Windows x64 · #6** — Repeatedly open, cancel, reopen and select files in Notes, Testing Journal and Backups. Try rapid clicks with a draft open. Check focus and unsaved text. Report Windows version and VM or physical PC.
- **Apple silicon · Beta 9 only · #8** — Record the chip and macOS version. Keep security protections enabled. Check Finder icon, native launch, setup, offline restart, audio, shortcuts, focus exit, pickers, printing and backup restore. Report pass, fail or untested for each item, including any launch block.

## Regression checks

- Edit a daily task and try to switch sections. Choose **Keep editing** and check that your changes remain. Try the same with a weekly subtask and the window close button. Choose **Discard changes** only with a throwaway edit.
- In Economy, open **Reset economy tracker** and choose **Cancel**. Confirm that balances and history are unchanged. Confirming the reset would clear all transactions, starting balances and trade history. Use an individual entry’s delete button if you only want to remove one transaction.
- Check the compass on the extracted EXE in Windows Explorer or on the app in Finder. The ZIP itself uses your system’s archive icon.

## Try a short session

1. Choose a theme, resize the window and check that the buttons are readable.
2. Pin a task with two subtasks. Complete one from the dashboard, hide the steps and restart. Check progress and visibility.
3. Create a note with a checklist and a picture. Move it to a folder, filter by category and try exporting it. Enter full-screen writing and choose **Exit focus**. Check that the title bar returns.
4. Try the sound previews and check that mute and volume settings persist. On Mac, try Command shortcuts and report which chip you use.
5. Disconnect networking, edit a note, close the app and reopen it. Confirm the edit persisted.
6. If you have a test workspace, restore a backup and verify the task, note and image.

## Send feedback

[Search reports](https://github.com/ganjahaze420/ESO-Command-Center/issues) or [open a bug report](https://github.com/ganjahaze420/ESO-Command-Center/issues/new?template=bug-report.yml). For design feedback, describe what you were doing and what you expected to happen. Posting requires a GitHub account.

**Issues are public.** Never attach workspace files, backup files, personal notes or sensitive logs. Crop screenshots and remove usernames, paths and character names. If data goes missing, stop editing and keep a private copy of the workspace before trying recovery.
