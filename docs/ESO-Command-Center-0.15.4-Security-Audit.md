# ESO Command Center Native security review · 0.15.4

December 19, 2026 · Linux amd64 · Follow-up to 0.15.3

## Scope and evidence

Reviewed local persistence, recovery, imports, attachments, dependency versions and distribution contents. All 125 tests passed, including rendering and regression tests. Formatting passed. Clippy completed with warnings. The extracted DEB executable matched the stripped release binary. Its offline check blocked IPv4 and IPv6 sockets, verified bundled assets and a temporary local save, and generated nine sounds. This does not establish full sandboxing or verify playback on a particular desktop. The installer was inspected without installing it on the user's Mint system.

The DEB contains the executable, desktop entry, icon and two documentation files. No personal workspace is packaged. Existing native saves are reused. A local Tauri workspace can appear as a read-only preview. The application has no requirement to migrate a Tauri backup.

## Changes and remaining exposure

- New portable backups omit nativePreviousNotes, originalContent and internal import tokens. Current drafts remain included. Old exports are unchanged. Local data and backup ZIPs remain unencrypted. Store them privately.
- Clear recovery history requires confirmation. It removes previous workspace and note history, original content, before-phase8c.json and import/reset undo history. Conflicts and symlinks can prevent cleanup. External exports, unlinked media and unsaved rescue copies can remain. This is not secure erasure.
- The checklist shares the workspace lock and checks for pending imports and stale state. Writes sync the parent directory. New private directories and files use modes 0700 and 0600. Check existing permissions separately.
- Native attachment copying verifies bytes before switching current links. Failure can leave unlinked files. Older recovery snapshots can still reference original files. Preserve the old folder if those snapshots matter.
- Workspace saves enforce 5,000 tasks and 50 MiB with warnings at 4,500 tasks or 45 MiB. Oversized existing workspaces can shrink. Preserve the whole directory before reducing one. Native loading is bounded at 100 MiB.
- Notebook JSON is capped at 25 MiB, text imports at 4 MiB and converted PNGs at 25 MiB. Note formatting runs have individual and aggregate limits. Validation covers settings and duplicate nested identifiers where present. Some legacy records lack IDs. Large archives can still consume significant memory within the 512 MiB uncompressed limit.

## Dependencies and release integrity

Compared locked versions with 1,642 RustSec records using a custom range check. Latest advisory date in the snapshot was 2026-12-17. Snapshot SHA-256 was 71454b209da93b2e5ee55a7b06d818e4c90dc55c8e0fec2789599a2b94605fe2. Checked 522 registry archive checksums across 524 package records including the app and local iced_glyphon. The vendored iced_glyphon 0.6.0 source matched upstream with a modified dependency manifest. ZIP moved from 2.6.1 to 9.10.0 with Deflate. LRU moved from 0.12.5 to 0.18.5.

All eight previously flagged advisory version matches cleared. Eleven distinct dependency names retain maintenance notices. These are chrono-tz, chrono, fxhash, instant, paste, pin-utils, rustybuzz, ttf-parser, zbus_names, zvariant and zvariant_derive. Review replacements and repeat a current advisory check before public distribution. This snapshot comparison is not a cargo-audit run or a guarantee against unknown defects.

The DEB is unsigned. No publisher key was supplied. Checksums detect accidental changes but do not authenticate a publisher. The source includes packaging/sign-release.sh for maintainers with an existing GPG key. Third-party notices are included. Project licensing remains a separate decision.
