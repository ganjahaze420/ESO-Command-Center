# ESO Command Center open beta

Choose Linux AMD64 or Windows x64. These are the two supported platforms going forward.

Read the [storage and testing guide](Beta-10-testing.md) before trying recovery or deletion. Keep an original Beta 9 backup. Beta 9 cannot restore newer backups containing shared attachment references.

## Choose your download

Open [Beta 14 on GitHub](https://github.com/ganjahaze420/ESO-Command-Center/releases/tag/v1.0.0-beta.14) and expand **Assets**, or choose a download below. The two automatically generated source archives are for developers.

| Your computer | Download | Installation |
| --- | --- | --- |
| Linux Mint or Ubuntu on Intel or AMD 64-bit | [Linux AMD64 ZIP](https://github.com/ganjahaze420/ESO-Command-Center/releases/download/v1.0.0-beta.14/ESO-Command-Center-linux-amd64.zip) | Extract the ZIP, open the DEB with the package installer and launch ESO Command Center from the Games menu. |
| Windows x64 | [Windows x64 ZIP](https://github.com/ganjahaze420/ESO-Command-Center/releases/download/v1.0.0-beta.14/ESO-Command-Center-windows-x64.zip) | Extract the download, then extract the application ZIP inside it. Run `eso-command-center-native.exe` from the extracted folder. |

## Protect your data

Before upgrading, use **Settings → Backups and recovery → Create Backup**. Store the encrypted `.eccbackup` file privately outside the app folder. Close the old version before starting the new one. An existing workspace can reappear after reinstalling because saves are stored separately. See [local data locations](../BUILDING.md#local-data).

Use a disposable workspace for restore tests. A restore replaces current records. Never test on the only copy of your data.

## Upgrading from an earlier beta

Back up your data and close the app first. On Linux, extract the ZIP and open the new DEB in the package installer. From a terminal in the extracted folder you can also run `sudo apt install ./eso-command-center-native_1.0.0-beta.14_amd64.deb`. On Windows, extract the portable app into a fresh folder and launch the new EXE.

## Try Beta 14

- Open **Player** for characters, builds and Player Tests. Open **Companion** for the roster, builds, routines and Companion Tests. Each dashboard has large buttons with icons and counts.
- **Companion Dailies** also has a direct shortcut. Pin individual activities to the Dashboard and switch between Open and Completed. Daily resets keep the pins.
- **Companion Tests** has its own history and search. Choose what to measure, rate behavior and reactions from menus, and write encounter notes in a larger editor. Extra conditions and custom gear expand on demand.
- **Economy** shows filtered income, expenses and net profit under your balances. Switch the category chart between spending and income, or minimize it and choose Show to bring it back.
- **My checklist** shows a count of overdue tasks. A subtle highlight pulses behind the count until you open the checklist.
- Removed an unused system theme detector and its flagged D-Bus dependency. Your selected app theme still applies.

See the [Beta 14 test checklist](Beta-14-testing.md) for navigation, routines, testing and Economy checks.

## Storage and recovery checks

- Try the optional app password in a disposable workspace. It starts off and is separate from your backup password. Check that opening the app prompts after enabling it.

- Save preferences with hardware acceleration off. Restart, check scrolling, images and text, then re-enable it and restart.
- Create a [password-protected backup](Beta-10-testing.md) of disposable records with a picture and a journal attachment. Try Cancel and an incorrect password, then restore with the correct password and verify both files. Try importing an older ZIP too.
- Export a long note with accents, checklists and pictures. Search the PDF and copy a sentence across a line break. Select text, choose **Save selection as PDF** and confirm surrounding text is absent. Cancel at the print confirmation before sending anything.
- **Windows x64 · #6** — Repeatedly open, cancel, reopen and select files in Notes, Testing Journal and Backups. Try rapid clicks with a draft open. Check focus and unsaved text. Report Windows version and VM or physical PC.

## Regression checks

- Edit a daily task and try to switch sections. Choose **Keep editing** and check that your changes remain. Try the same with a weekly subtask and the window close button. Choose **Discard changes** only with a throwaway edit.
- In Economy, open **Reset economy tracker** and choose **Cancel**. Confirm that balances and history are unchanged. Confirming the reset would clear all transactions, starting balances and trade history. Use an individual entry’s delete button if you only want to remove one transaction.
- Check the compass on the extracted EXE in Windows Explorer. The ZIP itself uses your system’s archive icon.

## Try a short session

1. Choose a theme, resize the window and check that the buttons are readable.
2. Pin a task with two subtasks. Complete one from the dashboard, hide the steps and restart. Check progress and visibility.
3. Create a note with a checklist and a picture. Move it to a folder, filter by category and try exporting it. Enter full-screen writing and choose **Exit focus**. Check that the title bar returns.
4. Try the sound previews and check that mute and volume settings persist.
5. Disconnect networking, edit a note, close the app and reopen it. Confirm the edit persisted.
6. If you have a test workspace, restore a backup and verify the task, note and image.

## Send feedback

[Search reports](https://github.com/ganjahaze420/ESO-Command-Center/issues) or [open a bug report](https://github.com/ganjahaze420/ESO-Command-Center/issues/new?template=bug-report.yml). For design feedback, describe what you were doing and what you expected to happen. Posting requires a GitHub account.

**Issues are public.** Never attach workspace files, backup files, personal notes or sensitive logs. Crop screenshots and remove usernames, paths and character names. If data goes missing, stop editing and keep a private copy of the workspace before trying recovery.
