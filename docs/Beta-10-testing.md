# Beta 10 testing notes — first batch

These changes are in development. Beta 9 remains the published release. Use a separate test account and fictional records. Keep original saves and backups private.

## Duplicate attachments (#13)

1. Attach two copies of the same text file with different names and captions to one note. Repeat in a player test and a companion test.
2. Create both a ZIP and a password-protected backup. The app reopens each temporary file through the import reader before publishing it. Protected exports can take longer because verification also unlocks the file.
3. Import each backup in a disposable workspace. Verify that the files, names, captions and order survive. Remove one copy, open the other, then export and restore again.
4. Repeat with an affected Beta 9 backup. The updated reader separates repeated attachment IDs in memory after checking the archive. Keep the original file. Use the updated reader for backups containing repeated attachments. Beta 9 cannot resolve the new shared file references.

## Transferred backups (#12)

In Settings, choose **Import backup** and select the original file directly. A protected backup renamed to .bin can trigger the password prompt when its header matches. The app still checks the password and the full archive. Avoid expanding or recompressing the backup.

On Intel macOS, try an unchanged ZIP from Linux through setup and Settings. Compare file digests privately before testing. If import fails, report only the application version, platform, steps and error category. The cause of the original Mac report remains unconfirmed.

## Character filters (#14)

Select a character, cancel deletion and check that the filter remains. Delete another character and confirm the selection still holds. Delete the selected character, then check All characters in Dailies, Weeklies, Goals and the dashboard. Open a new task and restart the app to check persistence.

## HTML export (#15)

Use a test note with one readable picture and one unavailable picture. Cancel at the warning and verify the destination is unchanged. Try again and choose **Export without missing images**. Verify that the readable picture appears, the result reports the omission and the original note stays intact.
