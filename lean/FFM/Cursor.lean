import Std

/-!
# Cursor movement for a fixed file listing

This models the index operations in `src/models/panel/cursor.rs`.
Row counts and page sizes are natural numbers. Up and Down are one-row pages.
The model excludes rendering, path lookup and other panel kinds.
-/
namespace FFM.Cursor

def Valid (rows : Nat) : Option Nat → Prop
  | none => True
  | some i => i < rows

/-- Selecting a nonexistent row clears the selection. -/
def select (rows : Nat) : Option Nat → Option Nat
  | none => none
  | some i => if i < rows then some i else none

def pageBy (rows : Nat) (cursor : Option Nat) (move : Nat → Nat) : Option Nat :=
  if rows = 0 then cursor
  else select rows (some (match cursor with | none => 0 | some i => move i))

inductive Command where
  | select (index : Option Nat)
  | ensure
  | next
  | previous
  | pageDown (size : Nat)
  | pageUp (size : Nat)
  deriving DecidableEq, Repr

def step (rows : Nat) (cursor : Option Nat) : Command → Option Nat
  | .select index => select rows index
  | .ensure => if cursor.isNone then select rows (some 0) else cursor
  | .next => pageBy rows cursor (fun i => min (i + 1) (rows - 1))
  | .previous => pageBy rows cursor (fun i => i - 1)
  | .pageDown size => pageBy rows cursor (fun i => min (i + size) (rows - 1))
  | .pageUp size => pageBy rows cursor (fun i => i - size)

def run (rows : Nat) (cursor : Option Nat) (commands : List Command) : Option Nat :=
  commands.foldl (step rows) cursor

theorem select_valid (rows : Nat) (index : Option Nat) : Valid rows (select rows index) := by
  cases index with
  | none => trivial
  | some i =>
    simp only [select]
    split <;> simp_all [Valid]

variable {rows i : Nat} {cursor : Option Nat}

theorem selected_iff : select rows (some i) = some i ↔ i < rows := by
  simp [select]

theorem pageBy_preserves (h : Valid rows cursor) (move : Nat → Nat) :
    Valid rows (pageBy rows cursor move) := by
  unfold pageBy
  split
  · exact h
  · exact select_valid _ _

theorem first_motion (h : 0 < rows) (move : Nat → Nat) :
    pageBy rows none move = some 0 := by
  simp [pageBy, select, Nat.ne_of_gt h, h]

theorem step_preserves (h : Valid rows cursor) (cmd : Command) :
    Valid rows (step rows cursor cmd) := by
  cases cmd with
  | select => exact select_valid _ _
  | ensure =>
    simp only [step]
    split
    · exact select_valid _ _
    · exact h
  | _ => exact pageBy_preserves h _

theorem run_preserves (h : Valid rows cursor) (commands : List Command) :
    Valid rows (run rows cursor commands) := by
  induction commands generalizing cursor with
  | nil => exact h
  | cons cmd rest ih => exact ih (step_preserves h cmd)

theorem empty_stays_clear (commands : List Command) : run 0 none commands = none := by
  have h := run_preserves (show Valid 0 none by trivial) commands
  cases he : run 0 none commands <;> simp_all [Valid]

/-- The final clamp absorbs Rust's saturating addition for any representable last row. -/
theorem saturation (size last limit : Nat) (h : last ≤ limit) :
    min (min (i + size) limit) last = min (i + size) last := by omega

theorem down_no_wrap (h : i < rows) (size : Nat) :
    ∃ j, step rows (some i) (.pageDown size) = some j ∧ i ≤ j ∧ j < rows := by
  refine ⟨min (i + size) (rows - 1), ?_, by omega, by omega⟩
  simp [step, pageBy, select, show rows ≠ 0 by omega, show min (i + size) (rows - 1) < rows by omega]

theorem up_no_wrap (h : i < rows) (size : Nat) :
    ∃ j, step rows (some i) (.pageUp size) = some j ∧ j ≤ i := by
  refine ⟨i - size, ?_, by omega⟩
  simp [step, pageBy, select, show rows ≠ 0 by omega, show i - size < rows by omega]

theorem down_up (size : Nat) (h : i + size < rows) :
    run rows (some i) [.pageDown size, .pageUp size] = some i := by
  simp [run, step, pageBy, select, show rows ≠ 0 by omega,
    show min (i + size) (rows - 1) = i + size by omega, h, show i < rows by omega]

theorem up_down (size : Nat) (h : i < rows) (fits : size ≤ i) :
    run rows (some i) [.pageUp size, .pageDown size] = some i := by
  simp [run, step, pageBy, select, show rows ≠ 0 by omega,
    show i - size < rows by omega, Nat.sub_add_cancel fits,
    show min i (rows - 1) = i by omega, h]

-- Examples mirror src/models/panel/tests_cursor_motion.rs.
example : run 3 (some 0) [.previous, .next, .next, .next] = some 2 := by decide
example : run 0 none [.next, .previous, .pageDown 10, .pageUp 10, .ensure] = none := by decide
example : run 5 (some 0) [.pageDown 3, .pageDown 100, .pageUp 2] = some 2 := by decide
example : run 5 (some 2) [.pageUp 100, .select none, .pageDown 2] = some 0 := by decide
example : run 2 (some 1) [.select (some 2)] = none := by decide
example : run 2 (some 1) [.select (some 2), .ensure] = some 0 := by decide
example : run 4 (some 2) [.pageDown 0, .pageUp 0] = some 2 := by decide

end FFM.Cursor
