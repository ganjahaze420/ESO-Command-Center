# ESO Command Center Native 0.15.4

## Before updating

Close the app and keep a private copy of your whole native workspace, normally ~/.local/share/eso-command-center-native or the corresponding folder under $XDG_DATA_HOME. Install the amd64 DEB and reopen the app. The package contains no personal save. Reinstalling reuses your local workspace. With no native workspace, the app can preview an existing Documents/ESO Command Center/app-data.json read-only. Fresh setup has eight standard companions and no personal records.

## Before retiring Tauri

No Tauri backup migration is required. Confirm that the workspace says Native / Editable. Open Settings → Backups and recovery. If you see **Copy attachments to native storage**, use it and wait for success. Check that the link count is clear, open attached files in Notes and Testing Journal, and export a new full native ZIP. Keep the originals privately if you need older recovery snapshots. Copying covers current links only.

## Changes to try

- Settings → Customize offers Murkmire, the original Tamriel colors, and Blackreach Caverns, a near-black theme with pale blue accents. Old Tamriel preferences still work.
- Economy → Reconcile asks for your current carried gold and optional repairs. Leave out bank gold. If you had 1,000 gold, earned 200 and already paid 50 for repairs, enter 1,150 and a repair cost of 50. The ledger should show 200 gained and 50 spent, leaving 1,150.
- Notes has a more prominent Dashboard button. Dashboard Open and Completed controls are smaller with the same colors and behavior.
- Companion and player build cards have more distinct actions. Try viewing, editing, duplicating and activating a build. Companion favorite, comparison, details and delete controls are easier to spot.
- Filter the companion roster by keepsake status. Locked, In progress, Unlocked and Unset work alongside existing filters.
- New portable backups omit previous note versions and internal import metadata. Settings offers a confirmed recovery history cleanup. See the security report for limits and remaining risks.
