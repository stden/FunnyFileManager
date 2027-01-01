# FFM counterexamples

These examples study the behavior of the Windows release build at the time
the models were added. Proposed rules in Lean do not change Rust behavior.

## Reproduced on the release binary

### F5 can overwrite a different destination

1. Copy a single file `a.txt` to an existing file named `target`.
2. While the question is open, rename `target` and create a directory called
   `target` containing a different `a.txt`.
3. Answer Overwrite. FFM replaces `target/a.txt` although the dialog showed
   `target`.

The [clash dialog](../src/models/overlay/existing_file.rs) remembers only
the source and policy. The [transfer](../src/ops/file/dialog.rs) parses the
destination again. [Destination](../src/ops/file/destination.rs) now interprets
the name as a folder. Bind each answer to its displayed destination and stop
or ask again if that binding changes.

### F6 can move an explicitly skipped file

1. Move `a.txt` to the existing file `target`.
2. Rename `target` before answering Skip. Optionally create an empty directory
   with the old name.
3. The source disappears. Its contents arrive at `target` or `target/a.txt`.

The free-name branch of `copy_one` bypasses the policy for a taken name.
F5 also copies to a newly free name after Skip. Distinguish an explicit
per-file Skip from the batch policy that skips collisions only.

[Transfer.lean](FFM/Transfer.lean) enumerates four destination states and
proves a candidate guard for a single regular file. [CheckTransfers.lean](CheckTransfers.lean)
drives the JSON automation protocol with the resulting counterexamples.
The unchanged F6 control passes. Both changed F6 cases and the F5 overwrite
case fail. The guard does not address changes during filesystem I/O.

### A hidden panel's menu changes the visible panel

Starting with two Full panels, press Ctrl+F2, F9, Alt+R, Enter. Right → Brief
makes the left panel Brief. Ctrl+F2 reveals that the right panel remains Full.
[Activation](../src/ops/menu.rs) queues the action even though selecting the
hidden panel failed. [MenuCounterexample.lean](FFM/MenuCounterexample.lean)
proves that guarding view changes preserves the opposite panel.

### Failed navigation loses the cursor position

In a listing `[.., a, z]`, select the folder `z`, move it away externally and
press Enter. FFM jumps to `..` instead of `a`. The [reload](../src/models/panel/listing.rs)
clamps the selection correctly. The [error handler](../src/ops/panel.rs)
then overwrites it with the stale index. [Recovery.lean](FFM/Recovery.lean)
proves the jump for every stale index in a nonempty listing.

### Tree paging falls short

At 24 terminal lines with at least 19 tree rows, Home then PageDown selects
index 16 even though 18 rows fit. [Tree input](../src/popup/tree.rs) reuses the
file panel's page size. [Geometry.lean](FFM/Geometry.lean) shows the two-row
difference for all heights of at least nine. Use the rendered body height
for keyboard paging.

## Predicted from the source and checked in Lean

- NetBox displays 17 entries at height 24. PageDown advances 16. The last visible
  row at zero-based screen coordinate 19 is outside the [mouse hit area](../src/mouse.rs).
  [Geometry.lean](FFM/Geometry.lean) compares it with the [sessions frame](../src/ui/sessions.rs)
  used by both local session lists and remote directories.
- In Windows Terminal, suppose Save setup persists a change from 16 to 20 but
  the profile write fails. A second Save setup after the profile becomes
  writable skips the update and reports success. [Recovery.lean](FFM/Recovery.lean)
  models the [save order](../src/ops/menu/settings.rs). Track pending profile
  writes separately from the settings already saved to YAML.
