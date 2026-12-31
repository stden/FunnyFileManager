import FFM.Font
import FFM.Cursor

/-! Counterexamples at the boundary between two otherwise valid transitions. -/
namespace FFM.Recovery

open FFM.Font

/-- src/ops/menu/settings.rs marks YAML saved before the Windows Terminal write.
    Assume YAML succeeds, the profile is installed, and use the same session. -/
structure Saved where
  yaml : Option Entry
  profile : Option Nat

def save (s : Saved) (edit : Option Entry) (profileOk : Bool) : Saved :=
  let requested := profileWrite true true s.yaml edit
  let size := if profileOk then requested.getD s.profile else s.profile
  ⟨edit, size⟩

/-- Even if the profile becomes writable again, the second Save setup no
    longer tries to update it. The user sees the ordinary success status. -/
theorem retry_misses_profile :
    let edit := submit none "20"
    let failed := save ⟨none, some 16⟩ edit false
    let retried := save failed edit true
    resolve (retried.yaml.map Entry.value) = some 20 ∧ retried.profile = some 16 := by
  decide

theorem repeated_save_cannot_repair (s : Saved) (ok : Bool) :
    (save s s.yaml ok).profile = s.profile := by
  simp [save, unchanged_skips_profile]

/-- src/models/panel/listing.rs clamps the index if the old entry disappeared.
    src/ops/panel.rs then reapplies the stale index and ensures a selection. -/
def failedEnter (remaining old : Nat) : Option Nat :=
  let refreshed := Cursor.select remaining (some (min old (remaining - 1)))
  Cursor.run remaining refreshed [.select (some old), .ensure]

/-- The selected last directory in [.., a, z] vanished before Enter. -/
theorem lost_last_directory :
    failedEnter 2 2 = some 0 ∧ Cursor.select 2 (some (min 2 (2 - 1))) = some 1 := by
  decide

theorem stale_index_jumps_to_first (remaining old : Nat)
    (nonempty : 0 < remaining) (stale : remaining ≤ old) :
    failedEnter remaining old = some 0 := by
  simp [failedEnter, Cursor.run, Cursor.step, Cursor.select, nonempty, Nat.not_lt.mpr stale]

end FFM.Recovery
