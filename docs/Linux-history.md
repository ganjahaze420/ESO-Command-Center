# Historical Linux development notes

For the current build, see [BUILDING.md](../BUILDING.md). Older instructions, including folder names and release plans, describe earlier builds.

# ESO Command Center Native · Beta 1

## Changes in 1.0.0-beta.1

Package version 1.0.0~beta.1 upgrades the existing installation in place. Back up the native workspace before installing. The application ID and local data location are unchanged.
The daily checklist and pinned daily, weekly and goal widgets show interactive subtasks by default. Each task remembers its dashboard visibility independently from the tracker.

Page headers now omit routine status labels. Read-only preview warnings, save notices and errors remain visible.

Settings → Backups and recovery → Create Backup saves a full ZIP. JSON import remains available. The importer checks archive member names before reading their contents and bounds each read by the declared size as well as the application limits. Use trusted backups only. Checksums do not authenticate the author.

## Changes in 0.15.5

Eastmarch replaces Blackreach Caverns. Previous Blackreach selections automatically open in Eastmarch. The light theme uses deeper role and equipment colors and adapts the Notes canvas without changing stored content. Full ZIP and JSON exports are unchanged. New tests check theme contrast, literal note titles and rejection of unlinked files even with valid checksums.

## Earlier release
[Changes and upgrade guide](ESO-Command-Center-0.15.4-Changelog.md) · [Security review](ESO-Command-Center-0.15.4-Security-Audit.md)

## Changes in 0.15.3

- Daily and weekly status filters and the goals archive choice persist separately. The selected character is shared. Search text survives navigation for the current session.
- Pin a goal from its card or editor. Each pinned widget has its own Open and Completed buttons. Unpin removes the entry from both views.
- In Companions, choose Manual with the whole roster visible. Drag a card onto another position or press Escape to cancel. Edit profile sets the keepsake status. Expanded builds group gear, skills and centered notes. Player builds have a highlighted Back to library button.
- The Crafting checkbox defaults on. Completed entries leave the main list and Dashboard and remain under Completed. Turn it off to keep completed traits visible.
- Achievement confetti spans the window when enabled.
- Economy → Select all transactions opens a review for the entire ledger, including filtered or hidden entries. Confirming returns balances to their opening amounts. Reset economy tracker also clears trade history and starting amounts. Both preserve goals and recalculate live progress. Back up before confirming.
- Reconcile accepts repairs already paid and missing from the ledger. Enter the carried amount after paying. With 10,000 tracked, 10,700 actual and 300 paid for repairs, the app records 1,000 income and 300 expense together. If the remaining difference is negative, it is another expense. The bank stays unchanged. Leave the repair field blank if you already recorded the expense.

See [OPEN-SOURCE.md](OPEN-SOURCE.md) for audio provenance, licensing considerations, editor extraction and Windows port notes.

## Install on Linux Mint

Use the amd64 DEB for normal installation. Close earlier versions and back up your current data first. Double-click the package, choose Install Package and open ESO Command Center Native in Games. No developer tools are required for this route. The following source instructions are optional for developers.

The app stores data on this computer. There is no advertising, analytics, online updater or cloud service. On startup the x86-64 Linux binary blocks IPv4 and IPv6 socket creation for the process and its threads. The file picker, display and local sound server use desktop services. Notes offers Copy link in place of browser launching. Choose local folders for your backups and media. A separately configured sync service can still copy files in folders it monitors.

## Fantasy sound effects

In **Settings → Customize → Sounds and celebrations**, try the nine preview buttons. They never change your data. There is one sound set. Volume starts at 75%. Existing master and category mute settings remain in effect.

| Action | Sound |
| --- | --- |
| Task | Soft struck bell |
| Subtask | Wooden tick |
| Uncheck | Muted descending pluck |
| Goal | Horn chord with a bell |
| Achievement | Harp arpeggio and shimmering bells |
| Income | Coins falling into a pouch |
| Expense | Coins scraping across wood |
| Transfer | Two metallic clinks |
| Reconcile | Coin and a sustained confirmation tone |

The sounds are synthesized in Rust, including the coin and wood effects. The WAVs in previews/ are examples. The installed app needs no audio files, separate players or network connection. It sends PCM directly to Mint's local PulseAudio-compatible socket. PipeWire-Pulse works through that same interface.

## Developer build

This archive contains the source, assets, tests, dependency lockfile and packaging script. Use a current Rust toolchain on Linux x86-64 and a local copy of libpulse-simple.so.0. Cargo is needed only to compile the source. A new build machine needs the dependency cache prepared in advance for an offline build. When cached, run the following from this directory.

```bash
cargo test --offline --locked
bash packaging/build-deb.sh
```

The native app normally uses ~/.local/share/eso-command-center-native. If you set XDG_DATA_HOME, look there instead of ~/.local/share. Existing installations use the same workspace. Back up the entire directory before upgrading. To try a separate, persistent copy without editing your normal native workspace, use the following from this directory.

```bash
(
  set -e
  data="${XDG_DATA_HOME:-$HOME/.local/share}"
  testdir="$(mktemp -d "$HOME/eso-editor-test.XXXXXXXX")"
  echo "Test data directory is $testdir"
  if [ -d "$data/eso-command-center-native" ]; then
    cp -a "$data/eso-command-center-native" "$testdir/"
  fi
  XDG_DATA_HOME="$testdir" cargo run --locked
)
```

Open **Settings → Backups and recovery** to try the new controls. If setup was skipped and the workspace is read-only, use Settings to create a native workspace. Setup can copy your Tauri data or start fresh. The app does not sync changes back to Tauri.

New saved transactions play sounds. Edits, deletions, cancelled reviews, failed saves, starting balances and reconciliations with no difference or repairs stay silent. Both transfer directions use the same two clinks. A shortfall converted to an expense uses the expense cue.

## Phase 15 · Settings, migration and dashboard

### What to try

1. Under **Settings → Workspace**, open Customize Dashboard. Move Character overview to a convenient spot, then finish customizing. Select a character with an assigned build. Click the active build to open its details. All characters shows the first three profiles.
2. Open **Settings → Customize**. Choose the floating Dashboard and Go to top buttons, the sidebar shortcuts or neither. Save, open a long list and try the controls. Notes retains its own navigation. The original showBottomNavigation preference now takes effect unless the sidebar shortcuts are enabled.
3. In Sounds and celebrations try the preview buttons, turn off task sounds and leave achievement audio on. Save before testing with real tasks. Master sound mutes both. Up to four sounds can play concurrently, so rapidly unchecking a task can play its own cue.
4. Restart and confirm your preferences, layout and data are still there. To try a backup restore, use the isolated copy instructions above.

### Comparison with the Tauri Settings screen

| Prototype feature | Native location or behavior |
| --- | --- |
| Characters and setup | Settings → Workspace. Initial setup also accepts backups directly. |
| Server, time zone and automatic resets | Settings → Customize → Server and resets |
| Manual daily and weekly resets | Settings → Task resets. Confirmation applies to every character. |
| Sound, fanfare and confetti | Settings → Customize → Sounds and celebrations. Task audio has a separate switch. |
| Floating controls | Settings → Customize → Color scheme. Sidebar shortcuts and floating controls are mutually exclusive. |
| Storage and backup management | Settings → Backups and recovery. Native ZIP includes My checklist. Tauri v1 ZIP and JSON imports keep the current checklist. |
| Factory reset | Reset workspace retains files and My checklist. This is a recoverable reset, not a disk wipe. |
| Dashboard widgets | Settings → Workspace → Customize Dashboard. Original widget order and visibility are used where native choices are absent. Native widths use grid spans. Tauri pixel dimensions are not converted. |
| Version and storage locations | Settings → About and Native workspace |

The comparison covers Settings and the linked dashboard controls. Other modules still need a final hands-on review on the target desktop.

### Moving from Tauri

The importer recognizes the original eso-command-center-backup manifest with format and data schema version 1. It checks SHA-256 hashes, attachment sizes and ownership paths, then copies linked Notes and Testing Journal attachments to native storage. No Tauri installation is required for the ZIP route. The original archive is unchanged. Native exports remain in the native format. No reverse conversion is included.

Use a full ZIP for migration with media. A plain JSON import strips file links. The setup option Copy save and finish still references the original Tauri media folders. Export a full native ZIP before moving those folders.

### Performance

Reset countdowns now search for the next daily and weekly boundary in at most 27 cycle evaluations combined, including the current cycle. The old scan checked up to 11,520 future minutes. The dashboard only subscribes to mouse movement for layout editing. The hidden economy, research and character widgets skip their content construction.

## Phase 14 · Backups and recovery

Close other copies of the app before testing. Use the isolated copy above for your first import or reset. Keep the original data folder and a separate backup until you have verified the result.

### Choose a backup

- **Create Backup** saves the native workspace, preferences, My checklist, linked images and attachments from Notes and both Testing Journal sections. Legacy file references require the original Tauri attachments at export time. Missing media stops the export. The ZIP contains independent copies and can be moved to another machine. Unlinked files and older recovery snapshots are excluded.
- **Import backup** accepts older JSON files. This keeps your checklist and removes media references from the imported records.
- **Check storage** counts files in the native data folder including recovery files and unused media. It ignores symbolic links. Media stored externally in the Tauri folder is excluded.

Choose a new filename outside the native folder. Existing files are never replaced. Backups are unencrypted. Keep them private. The manifest checks SHA-256 hashes for corruption. It cannot identify who made the archive. Only load backups you trust.

### Restore or reset

Choose **Import backup** and select a native ZIP, a Tauri version 1 ZIP or compatible schema version 1 JSON. Review the source, counts and checklist warning. Cancel leaves the workspace unchanged. Import and replace establishes a fresh task reset baseline so old reset dates do not immediately clear progress.

**Reset workspace** restores the original companion roster, removes personal records from the active workspace and returns preferences to defaults. My checklist stays in place. Reset leaves media on disk for recovery. It does not securely erase files.

**Undo last import or reset** restores the previous native workspace and checklist, including their original file references. It discards subsequent edits. Ordinary saves leave this snapshot intact. A new import or reset replaces it, and undo consumes it. An initial import without an active native workspace has no undo snapshot. **Restore previous copy** remains a separate one-save recovery for the workspace alone. If an import is interrupted, reopen the app to finish recovery before editing.

Limits include 50 MiB per workspace or checklist, 25 MiB per media file, 10,000 ZIP entries and 512 MiB total uncompressed. Large backups need additional free memory and disk space. Existing media remains available for recovery and failed imports can leave unlinked copies.

### Suggested test on an isolated copy

1. Export a full ZIP. Add a temporary note, then select the ZIP and cancel. Confirm the note remains.
2. Import the ZIP. Check that the temporary note is gone and open a saved attachment. Check My checklist and your color scheme.
3. Choose Undo last import or reset. Verify the temporary note returns. Close this test instance before launching your normal workspace.

## Phase 13 · Appearance and preferences

Choose Murkmire for the original green and gold, Eastmarch for snow white and glacier blue, Winterhold for ice blue, Elsweyr for copper, Moonshadow for violet, Summerset for teal and gold, or High contrast for black with bright accents. Selecting a scheme previews it immediately in Settings. Gear quality colors, role badges and custom text formatting in Notes keep their meanings.

- Try a scheme, then select Cancel to return to your saved appearance. Choose Save preferences to keep the changes across restarts.
- Try compact margins or pin Dashboard and Top below the sidebar menu. The Notes editor has its own navigation. Restore original appearance resets the appearance controls. Save to keep the reset.
- Change the server, time zone, daily and weekly reset schedule, automatic resets, sound, achievement chime and confetti here. Changing the schedule establishes a new reset baseline while preserving existing progress.

To check your upgrade, save a different scheme and restart. Open a build in the Testing Journal and check gear colors, then open a formatted note. Return to Settings and cancel a second preview to confirm the first scheme returns.

## Phase 12 · Achievements and Collections

The Achievements page now edits the trackers in your native workspace. It uses the same records as earlier previews. These are manual trackers. The app has no connection to the game.

- Choose New tracker. Select Achievement, Collection, Gear Collection, Motif Collection, Antiquities, Zone Completion or Custom Goal. Give it a title, category, priority and target. Keep it account-wide or choose a character from the roster. You can also enter a character name manually.
- Use Add milestone for a checklist. Rename, check, reorder or remove milestones inside the editor. Press Enter in a milestone field to add another. Save tracker commits all edits. Closing the app or leaving the section with an open draft asks before discarding it.
- On the main page, use +1 and -1 to change the manual count. Check off milestones directly. These changes save immediately. Up and Down swap adjacent visible trackers. Deletion asks for confirmation and removes the tracker and its milestones together.
- Use Active, Nearly done, Completed or All. Search includes milestone titles and notes. Filters cover type, category, scope and priority. Summary cards count the whole workspace. Nearly done means an active tracker at 75% or higher. Overall is the mean of all progress percentages.

### How completion works

A tracker completes when the count reaches its target or every milestone in a nonempty checklist is checked. In linked mode, each checked milestone adds one to your manual count. In independent mode, the checklist does not change that count. Until completion, the progress bar uses the lower of numeric and checklist progress when both are tracked independently. These rules match the prototype.

A newly completed tracker moves out of Active. Use Completed or All to find it again. To reopen it, lower the count below target and leave at least one milestone unchecked if there is a checklist. The date follows your selected time zone. Editing a finished tracker's notes keeps its original completion date.

Completion confetti and the short chime respect the setup preferences. Both Completion sounds and Achievement sounds must be on for audio. Playback uses the local desktop audio service. These settings can be changed by running setup again from Settings.

### Quick desktop check

Create a disposable Gear Collection with a target of four, manual progress of two and two milestones. Enable linked progress. Check the first milestone and verify 3/4 under Nearly done. Check the other and find the tracker under Completed. Uncheck it to reopen the tracker. Restart and verify progress was kept.

## Phase 11 · Crafting

Crafting takes the place of the Trait research preview. It uses the same workspace records. Back up the whole native directory before testing. A native workspace is required to edit research and access the reference screens.

### Trait research

Choose Add research, a character or Account-wide, and one of the four crafts. Enter the trait, optional item piece, local start time and duration in hours. Use 0.5 for 30 minutes. A new record defaults to six hours. Use the duration shown in the game, including any reductions. The tracker uses elapsed time and the selected app time zone. A skipped spring hour is rejected. A repeated hour defaults to the earlier occurrence. Existing timestamp offsets are preserved when editing other fields.

Search by trait, item or character. Filter by character, craft or status. Account-wide entries remain visible when a character is selected. The displayed status comes from the timer. Finished research stays in the list until removed. Deleting an entry asks for confirmation. Changing sections with an open form asks before discarding.

The Dashboard shows the next four active completions in finish order and follows its character filter. View research opens the active list. The widget hides when nothing is active and remains available while customizing. Enable, resize or reposition it in Customize dashboard.

### Alchemy

Search 40 products covering 165 recipes. Expand a product to see the ingredients and effects for each combination. Mix reagents accepts one to three distinct ingredients and returns combinations containing all selections. For two or more selections it also lists traits shared by every chosen reagent. This is a catalog lookup. Shared traits alone do not predict every in-game result. Reagents lists 38 ingredients. Solvents lists nine potion and nine poison tiers.

### Enchanting

Search 36 CP 160 glyphs by name, effect or rune, filter by equipment and polarity, or use Rune finder to match an essence with Repora or Itade. The selected aspect changes the recipe and quality color. Magnitudes are fixed reference examples from the prototype. Rune directory includes all 16 potency pairs in the supplied data, plus aspects and essences.

The reference lists are bundled offline from your Tauri prototype. The data has not been independently checked against a newer game patch. The original source list cites ESO-Hub and ESO-PvP. No game connection is required.

### Quick desktop check

1. Create a test entry using the current time and a duration of 0.05 hours (three minutes). Switch to the Dashboard, follow View research and confirm the remaining time decreases. When it finishes, look under Completed.
2. Under Alchemy → Mix reagents, choose Columbine and Bugloss. Look for Restore Health and Restore Magicka, then expand a matching recipe.
3. Under Enchanting → Rune finder, choose Makko, Itade and Kuta. Check that Glyph of Absorb Magicka appears in gold.

## Phase 10 · Economy

The ledger is local to your native workspace. It tracks ESO gold manually. It does not read game files or sync with the game or Tauri.

- Existing native transactions appear automatically. Starting balances are the gold held before the oldest entry. For an empty ledger, use your current carried and bank amounts. Use 0 for an empty account. Changing the starting amounts preserves and reapplies all entries.
- Income and Expense can use either account. Enter whole gold, optionally grouped with commas. Bank transfer moves gold either way and never changes total gold or profit. Review shows balances before and after the change. Negative projected balances produce a warning and are allowed so you can backfill missing transactions.
- Without an additional repair, Reconcile compares the carried balance to an actual amount. A surplus becomes a proposed income entry. A shortfall opens an expense form. A match adds nothing. Review and confirm before saving.
- Edit or delete a transaction directly from its history card. Deletion requires confirmation. The previous native workspace copy is available in Settings until another save. Back up your data directory independently.
- Search, category, type and date filters affect the history and its income, expense and net figures. The three balances at the top and long-term goals always use the whole ledger. This week starts Sunday. Custom dates include both endpoints. Dates follow the app time zone. The editor uses 24-hour local time. A repeated hour uses its first occurrence for new timestamps. A skipped hour is rejected.
- The Dashboard includes resizable Economy and Gold goal widgets. The goal widget follows the character filter and shows the first active Economy goal. Manage goals under Long-term goals. Choose total gold, bank gold or net profit for the metric.

### Quick desktop check

Use the separate workspace instructions above if you want to try disposable transactions. Note your starting total and profit, deposit 1,000g and check that carried gold fell by 1,000g and bank gold rose by 1,000g. Check that total and profit stayed the same. Try editing the transfer and switching its direction, then confirm a deletion. Reopen the application and check that balances persisted.

## Phase 9.1 · Testing Journal

Expanded snapshots in Review and saved tests use the same gear quality colors as the build screens. Colors follow the saved snapshot, including jewelry and weapons.

The native workspace now supports editing player and companion tests. Existing records are read from playerTests and companionTests. The read-only preview stays read-only.

1. Choose New player test or New companion test. Dates default to the configured time zone. A companion test needs a companion. Both build links are optional. Selecting a build takes a snapshot, so changing its gear later does not rewrite the test. Editing the notes keeps the old snapshot. Selecting a different build replaces the snapshot.
2. Choose any combination of damage, healing, tank, support and behavior. Leave all unchecked for a notes-only test. Enter optional results in their displayed units. Use nonnegative numbers without thousands separators. Add named custom measurements for other units. Unchecking a group preserves previously entered results. Clear unwanted values individually.
3. Add conditions, custom companion details, observations, tags and attachments. Preview a file or edit its caption. Supported formats are PNG, JPG, JPEG, WebP, TXT, LOG and CSV, up to 25 MiB each. Image previews fit within 1800 × 1200. Text previews show the first 64 KiB.
4. Review and choose Save test. Drafts require an explicit save. Cancelling, switching sections or closing the app with the wizard open prompts before discarding. Drafts do not survive a crash.

Use search and the Player or Companion filter to find records. Open a record to expand historical builds, inspect files, edit the test or delete with confirmation. Companion profiles also have a View in journal action. When editing a saved test, attachment controls are in step 3.

Native file copies are stored under journal-v1/files in the native data directory. Copies are made when selected. Cancelling a draft, detaching a file or deleting a test does not erase the physical copy. This supports recovery but can leave unused files. The previous workspace copy in Settings can restore the last committed change until another save replaces it. Keep independent backups of the full data directory. Existing Tauri attachments need the original attachments/testing-journal directory beside the Tauri app-data.json file. Use ESO_REFERENCE for a nonstandard source. No Tauri files are modified.

### Suggested desktop test

Create a disposable test for Sharp-as-Night, link a build, record survival time and a custom taunt uptime, then attach one image and one text log. Save and restart. Open the record from the companion profile, preview both files and change just the observations. Verify the snapshot and results stayed intact. Try a player test without a build, then cancel a deletion and confirm the record remains.

## Moving notes

- Current native notes open automatically. Existing IDs, tags, attachment references and additional record fields are retained. On the first body edit the old content is preserved in originalContent. The nativeDoc field stores full formatting.
- To bring over the separate Phase 8B or 8B.1 notebook, use Notes → Import and choose ~/.local/share/eso-notes-lab-8b/notes.json. Use Ctrl+H in the file picker to show hidden folders. If you used ESO_NOTES_DIR, choose notes.json there instead. Keep images/ beside it. This copies all notes and their inline images. Import only once to avoid duplicates.
- Import also opens UTF-8 text, Markdown and HTML up to 4 MiB. Export saves a single note body. HTML embeds inline images. Keep the images/ directory with Markdown exports. Text drops styles and images. Exports omit attachment files and note metadata. External CSS, complex layouts and remote images may be lost. Large exports can exceed the import limit.

## Writing

- Choose New, set a title and click in the writing area. Choose a paragraph type, font, size, text color or highlight. Apply bold, italic, underline, strike, alignment, indentation and spacing. Click a checklist marker to toggle it.
- Double-click a word or triple-click a paragraph. Shift-click extends a selection. Ctrl+Left/Right moves by word. Ctrl+Backspace/Delete deletes by word. Ctrl+Z and Ctrl+Y undo and redo body edits. Undo history resets when changing notes or modes. The clipboard uses plain text.
- Ctrl+B, Ctrl+I and Ctrl+U apply formatting. Ctrl+Shift+B clears inline styling. Ctrl+K edits a link. Ctrl+F opens case-sensitive find and replace. Ctrl+S saves. Ctrl+N creates a note. Shortcuts apply with focus in the writing area.
- Table inserts a table. Each row is a paragraph with tab-separated cells. Put the cursor in a row to add or remove rows and columns. Choose Paragraph to leave table formatting.
- Image inserts a picture above the current paragraph. Select that paragraph to choose alignment, width or removal. Use separate paragraphs for multiple images.
- Files manages separate attachments. Add PNG, JPEG, WebP, TXT, CSV or LOG files up to 25 MiB each. Preview, edit captions or remove links. Text previews show the first 64 KiB. Legacy attachments need the original Documents/ESO Command Center/attachments/notes folder or the matching location beside ESO_REFERENCE. The native app leaves those files in place.
- Markdown opens a draft with preview. Applying it replaces the visual body after confirmation. Duplicate first to preserve exact formatting. Discard draft returns to the original visual body.
- Show notes opens the list. Search, pin, archive, sort, duplicate or delete notes there. Hide notes frees space in a small window.

## Saving and recovery

Autosave runs after about two idle seconds. The app also saves when leaving Notes or closing. If a different instance changes the workspace, export your edits to a new file before resolving the conflict.

The main file is workspace-v1.json. Native images and file attachments live under notes-v1/. Removing a picture or attachment leaves its file available for recovery. The first Notes write creates notes-v1/before-phase8c.json if absent. This snapshot contains workspace data only. **Recovery** restores the previous saved collection of notes while keeping other sections unchanged. Autosave can advance that snapshot. Keep independent backups of the whole native directory and any original Tauri attachments you use.

## Desktop checks

Try a disposable note with formatted text, a checklist, a table, an image and a file. Switch to Dashboard, reopen Notes and restart the application. Confirm the content, captions and styles persisted. On a duplicate, test find and replace, Markdown preview, deletion and Recovery. The automated tests exercise the editor model, native storage, conflicts and headless rendering. Desktop file pickers, clipboard integration, window-manager behavior and complex input methods still need interactive testing.
