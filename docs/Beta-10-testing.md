# Beta 10 testing notes

Beta 10 is available for Linux, Windows and Intel Mac. Apple silicon remains on Beta 9. Use a separate test account and fictional records. Keep original saves and backups private.

## Duplicate attachments (#13)

1. Attach two copies of the same text file with different names and captions to one note. Repeat in a player test and a companion test.
2. Use **Settings → Backups and recovery → Create Backup** to create an encrypted backup. Use an existing Beta 9 ZIP for legacy import coverage. The app reopens each temporary file through the import reader before publishing it. Protected exports can take longer because verification also unlocks the file.
3. Import each backup in a disposable workspace. Verify that the files, names, captions and order survive. Remove one copy, open the other, then export and restore again.
4. Repeat with an affected Beta 9 backup. The updated reader separates repeated attachment IDs in memory after checking the archive. Keep the original file. Use the updated reader for backups containing repeated attachments. Beta 9 cannot resolve the new shared file references.

## Transferred backups (#12)

In Settings, choose **Import backup** and select the original file directly. A protected backup renamed to .bin can trigger the password prompt when its header matches. The app still checks the password and the full archive. Avoid expanding or recompressing the backup.

On Intel macOS, try an unchanged ZIP from Linux through setup and Settings. Compare file digests privately before testing. If import fails, report only the application version, platform, steps and error category. The cause of the original Mac report remains unconfirmed.

## Character filters (#14)

Select a character, cancel deletion and check that the filter remains. Delete another character and confirm the selection still holds. Delete the selected character, then check All characters in Dailies, Weeklies, Goals and the dashboard. Open a new task and restart the app to check persistence.

## HTML export (#15)

Use a test note with one readable picture and one unavailable picture. Cancel at the warning and verify the destination is unchanged. Try again and choose **Export without missing images**. Verify that the readable picture appears, the result reports the omission and the original note stays intact.

## Backups and startup (#17)

Close all earlier versions before testing. A clean profile starts with setup. Skipping shows sample records. The app no longer searches Documents for an old workspace at startup. Existing native workspaces still open automatically. Use **Import backup** for a protected file, an original ZIP or a workspace JSON file. A JSON file alone cannot supply media bytes. Keep older folders until any linked attachments have been copied and verified.

**Create Backup** writes only encrypted `.eccbackup` files. Enter the same password twice, with at least 12 characters. Store the password separately. There is no password recovery. This password protects the exported file only. Local saves, recovery copies and older ordinary ZIPs remain readable. Try cancelling at both the password and file prompts. A mismatch or cancellation must leave no new file. Test a restore with a wrong password first and confirm the original workspace stays intact.

## Local storage and removal (#16, #41)

Close older versions first. The new maintenance lock coordinates updated instances only. Use a disposable OS account with fictional records. The local folder is `eso-command-center-native` under the platform’s local data directory, normally Linux `~/.local/share`, Windows `%LOCALAPPDATA%` or macOS `~/Library/Application Support`.

- **Scan for unused files** lists a count and estimated size. Cancel first. Check a second open instance blocks cleanup. Save a draft with pictures, restore a backup with shared attachments and check recovery after cleanup. Current, previous, undo, draft and history references must survive. An unreadable snapshot or pending import must block cleanup.
- **Reset workspace** changes the workspace. **Clear recovery history** removes specific recovery copies. Neither is a complete uninstall or data wipe.
- **Danger Zone → Delete all application data** removes the current user's managed workspace, checklist, setup, preferences, media, histories, rescue copies and recognized temporary files. Keep an exported backup outside storage. Try an incorrect phrase and cancel both confirmation steps. Then type `DELETE`, continue and confirm permanent deletion. The app closes and setup appears at next launch. If interrupted, reopen and confirm again to finish.
- Uninstalling the app alone can leave local data behind. Deletion leaves the program, unrelated files, external originals and exported documents in place. Empty directories and coordination locks may remain. This is ordinary file removal and cannot guarantee forensic erasure.

## Long-term recovery tests (#43)

Run `cargo test --locked` for the 1,095-day reset simulation, 120 tasks, ledger history, duplicate attachment bytes, wrong password, import recovery and simulated disk-full write. Run `cargo test --locked decade_at_task_limit -- --ignored` for the 3,653-day case with 5,000 tasks. Both use synthetic workspaces and advance a simulated clock before populating the full ledger and task list. No real disk is filled. Record the platform, result, elapsed time and peak memory when available.

## Optional application password (#22)

Complete first-run setup with a new workspace or by importing a backup. Choose whether to set an application password. The default is off. Skipping setup leaves it off. Rerunning setup preserves the existing choice. In **Settings → Privacy & Security**, enabling requires a matching password of at least 12 characters. Changing or disabling requires the current password.

This is a local opening prompt. It does not encrypt workspace files, images, notes, the checklist, attachments or recovery copies. People who can access your files can read them or remove the lock. Use your operating system account and disk encryption for file protection. There is no online account, password escrow or in-app password recovery. The app saves a salted Argon2id verifier separately from workspace data. The password itself is never exported. Exported backup passwords are independent.

Test cancel, mismatch, wrong password, restart, change, disable and re-enable in a disposable profile. Try a backup restore and check the local lock remains enabled. Confirm a locked startup cannot navigate, show personal records or run automatic resets until unlocked. Confirm permanent deletion removes the local verifier with the other managed files.
