# ESO Command Center · Beta 2 security and bug review

19 December 2026 · Private test build 1.0.0-beta.2 · Linux x86-64 and Windows x64

**Decision** — Continue private testing with a separate, trusted backup. I could not substantiate a high-severity archive integrity bypass or execution of imported note text in the reviewed paths. The review did confirm file-handling, recovery, memory and navigation concerns. It does not certify the application as secure.

## What matters to a tester

- Create a backup before upgrading and keep it outside the application folder. Store it somewhere private, preferably on encrypted storage. Use only backups whose origin you trust. Avoid sending saves, recovery files or real notes with bug reports.
- Workspace files, recovery copies and exported ZIPs contain readable data. Anyone who can read those files can read their content. The app does not authenticate who created an archive. Internal SHA-256 checks detect inconsistency but cannot establish sender identity.
- On a shared computer, use your own operating system account and a private data folder. Avoid running the application as an administrator. If an import fails, keep the original backup and any recovery files until you confirm your data is intact.
- Windows is a cross-compiled, unsigned preview. The Linux direct IP socket filter does not run on Windows. Local operation is a design goal. Neither build is a complete operating system sandbox.

## Review of the nine supplied concerns

| Reported concern | Evidence and decision | Beta 2 change or remaining risk |
|---|---|---|
| Lost navigation errors | Partly confirmed. In src/main.rs, navigation returns a scroll task. In src/achievements.rs, State::close returns unit. Dropping a scroll task did not demonstrate a suppressed save error. | Chain the navigation task and check the destination before opening a build or companion test. Prompt before leaving a player build, including on window close. |
| Duplicate note validation | No mismatch demonstrated. src/store.rs checks changed notes with the same bridge::book parser used by the workspace editor in src/notes/bridge.rs. The file named store_2.rs was not in this tree. | Retained the check to prevent saving notes the editor cannot reopen. Limits include a million document characters across the notebook. |
| Manifest or media bypass | No bypass demonstrated. src/backup.rs removes the manifest before comparing file sets. Native entry names use fixed directories and lowercase content IDs. Legacy IDs allow ASCII letters, digits, underscores and hyphens. Percent escapes are outside that grammar. Native prepare checks hashes and linked-file coverage before install. The separate copy-linked action reads local files. | Reject names that collide after ASCII case folding. Existing entry, digest, linkage and size checks remain. Only generated media paths are installed. Legacy conversion remains supported. |
| Backup and recovery disclosure | Confirmed confidentiality limitation. Severity depends on who can access the files. | Identical unreadable workspace bytes reuse a single recovery path. Different failures can still retain separate copies. Earlier copies remain. No encryption or sender signatures added. |
| Export destination | The previous check could fall back to comparing an unresolved workspace path. | Interactive export now requires successful resolution of both existing directories and excludes descendants of the workspace. Unresolved locations fail closed. |
| Attachment retries | An interrupted legacy copy could leave an unreferenced file and generate another on retry. | Use a stable ID derived from record, section, attachment ID and content. Reuse matching bytes and reject conflicts. Different logical attachments remain separate. Unreferenced files can remain after interruption. |
| File links and races | Some backup, portrait and attachment reads used ordinary opens. | Use bounded platform reads, regular-file checks and link checks. Linux refuses final symlinks. Windows additionally checks the opened handle for reparse points. Parent directories can still change between operations. Full race resistance in a hostile writable directory has not been established. |
| Predictable temporary names | Existing exclusive creation prevented replacing an existing temporary file. A collision could prevent a save. | Use process, time and counter names with exclusive creation and bounded retries. These names provide uniqueness, not secrecy. |
| Peak memory | Confirmed repeated allocations by inspection. No peak memory measurement was made. | Borrow snapshot values during serialization, count recovery bytes without a second full buffer, deserialize undo into typed fields and release buffers earlier. Large imports still hold media and parsed JSON in memory. The 512 MiB unpacked ZIP cap is not a RAM cap. |

## Verification

- Rust 1.95.0. The locked offline Linux test suite passed 135 tests with zero failures or ignored cases, including 20 in the backup module. Coverage includes interrupted recovery, stale saves, ZIP round trips and undo, linked media, checksums, literal note markup, case and path restrictions, unsupported inputs, save limits and temporary file separation. New tests cover interrupted copy retry, link rejection, destination boundaries, active weapon display, player draft navigation and achievement thresholds. Existing lifecycle tests now exercise companion and player off hands and custom journal fields.
- Formatting and diff whitespace checks passed. Clippy completed with 14 application warnings and six additional test warnings, including control-flow simplifications, needless borrowing, complex types and test initialization. The complete diagnostic log and test names are included in the source bundle.
- A local version-range check compared Cargo.lock against 1,643 RustSec advisory records dated through December 18. All 522 cached registry package archives matched the lockfile checksums. No applicable non-informational advisory surfaced in this check. This was a custom comparison, not cargo-audit. The local project and vendored iced_glyphon have no registry checksum in that count. Matching a lockfile does not independently verify the origin of the lockfile or audit dependency source.
- Sixteen version entries received unmaintained notices across chrono, chrono-tz, fxhash, instant, paste, pin-utils, rustybuzz, ttf-parser, zbus_names, zvariant and zvariant_derive. Track direct date and timezone dependencies first and retest reset schedules before replacing them. The source bundle includes the exact version and advisory list.
- Built the Debian package and inspected its five installed files. Extracted the finished package and ran its executable with --offline-check. IPv4 and IPv6 socket checks, temporary save, bundled assets and generation of nine sounds passed. No personal workspace or user backup was included. Audio hardware playback and installation on Mint were not tested here.
- Cross-compiled Windows x64 and inspected its executable format and imports. Verified ZIP readability and equality to the packaged inputs. No Windows execution, filesystem behavior, sound playback or runtime network verification for this build.

## Bug fixes and remaining checks

The previous achievement filter required 75 percent and used the smaller independent progress value. The new exact two-thirds threshold excludes completed achievements. Independent mode uses the higher fraction. Linked mode adds checked milestones to manual progress against the target. Incomplete percentages display at most 99 percent.

The companion profile used the stored fallback weapon even when a build was active. Roster and profile now use one lookup. Both player bars keep separate optional off hands. Secondary equipment fields are removed on save when incompatible. The requested five equipment choices include Shield in either position. This is a recording tool and does not validate every in-game combination. Dual-wield hints exclude shields.

Before wider distribution, run the Windows checklist on a clean account, review directory protection and recovery retention, measure peak memory on large legitimate notebooks and archives, and test interrupted imports on an isolated workspace. No continuous monitoring, exhaustive review of third-party or vendored code, independent penetration test, power-loss simulation or platform-wide security certification was performed.

## References

- [OWASP File Upload Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html)
- [RustSec advisory database](https://rustsec.org/) and [advisory source](https://github.com/RustSec/advisory-db). The database archive used had SHA-256 1b4cca95e774718623d4523a1e663b151532d9f1e9f331f7f58c55337bf7c143.
- [ESO-Hub Twin Blade and Blunt](https://eso-hub.com/en/skills/weapon/dual-wield/twin-blade-and-blunt)
