# Beta 9 · Backups and maintenance

## Protect a backup

1. Open **Settings → Backups and recovery → Create password-protected backup**. Enter a unique passphrase twice. Use at least 12 characters and store it separately. There is no recovery service.
2. Choose a new filename ending in `.eccbackup` outside the workspace. Keep the file private. It includes your records, notes, current attachments and checklist. Local saves, recovery history and regular ZIPs remain unencrypted.
3. To check a copy, choose **Import backup** and unlock it. Review the summary and cancel to leave current data alone. To restore, confirm replacement only after checking the summary. A wrong password or damaged file stops before replacement.

For an existing ZIP, keep the original private until you have verified the protected copy. If the app already holds the same records, export them directly. Otherwise restore the ZIP in a separate disposable OS account first, then create the protected backup. Test a complete restore there before retiring old copies. Older releases cannot open protected files.

## Format for maintainers

The v1 file contains the eight ASCII bytes `ECCBAK01`, 16 random salt bytes and a 12-byte random nonce followed by the encrypted native ZIP and a 16-byte authentication tag. The 36-byte header is authenticated as associated data. RustCrypto Argon2id v19 derives 32 bytes from the exact UTF-8 password (maximum 1,024 bytes) with 65,536 KiB of memory, three passes and one lane. RustCrypto AES-256-GCM protects the ZIP. Passwords are never written by the app. The ZIP is processed in memory and large backups can need substantially more RAM than the file size.

The encrypted payload is limited to 530 MiB. Standard ZIP validation runs after authentication. Limits include 10,000 entries, 512 MiB expanded total, 50 MiB per workspace or checklist, 4 MiB manifest and 25 MiB per attachment. Names, file types, checksums and media references are checked before review. This feature provides no protection against someone who can read the original workspace.

## Release checks

GitHub Actions runs Clippy on all four desktop targets and checks the lockfile with cargo-audit and cargo-deny on pull requests and release builds. The dependency workflow also runs weekly. These tools run on build systems only. Dependabot groups weekly Cargo and Actions updates. Review the lockfile diff, update packaged notices and test before merging.

Known RustSec vulnerabilities, incorrect code flagged by the Clippy correctness group, disallowed licenses or sources, dependency bans and failing tests block publication. Multiple dependency versions and maintenance notices require review each release. There are no advisory ignores. Any future exception needs a tracked issue, owner, justification and explicit expiry no later than the next beta. Remove expired exceptions before release.

## Lockfile review · December 21, 2026

The local RustSec scan found zero known vulnerabilities and 13 unmaintained package versions. The previous lockfile had 16 maintenance notices. Moving rfd from 0.15.4 to 0.18.0 removed the second zvariant family. The app uses the default portal backend on Linux. The image dependency enables PNG, JPEG and WebP. The PDF layer uses the existing skrifa font reader.

| Targets | Maintenance notices | Dependency path and follow-up |
| --- | --- | --- |
| All desktop builds | chrono 0.4.46, chrono-tz 0.10.4 | Direct time and zone dependencies. Test daylight saving boundaries and reset schedules before migrating. |
| All desktop builds | fxhash 0.2.1 | scraper through selectors. Review the next parser upgrade with the Notes import suite. |
| All desktop builds | rustybuzz 0.14.1, ttf-parser 0.20.0, 0.21.1 and 0.25.1 | Iced text and window dependencies. Retest Unicode layout, fonts and PDFs on the next compatible graphics update. |
| Linux | zvariant 4.2.0, zvariant_derive 4.2.0, zbus_names 3.0.0 | Iced core through dark-light and zbus 4. Review the parent upgrade with desktop theme detection and file pickers. |
| Both Mac targets | paste 1.0.15 | wgpu-hal through metal. Retest rendering on Intel and Apple silicon when updating Iced. |
| Outside the four default desktop builds | instant 0.1.13, pin-utils 0.1.0 | Target-specific dependencies including the web timer chain. Recheck if adding new targets or features. |

Reproduce with `cargo audit`, `cargo deny --locked check licenses bans sources`, `cargo tree --locked --target all -i instant` and the corresponding per-target trees. Review all 13 notices again before the next release. See the [manual desktop checks](Open-beta.md) for remaining hardware coverage.
