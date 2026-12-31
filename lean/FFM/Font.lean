import Std

/-! Font preferences from src/models/settings.rs, src/font.rs and src/ops/menu/settings.rs. -/
namespace FFM.Font

inductive Preference where
  | system
  | points (n : Nat) (valid : 8 ≤ n ∧ n ≤ 36)
  deriving DecidableEq, Repr

def Preference.size : Preference → Option Nat
  | .system => none
  | .points n _ => some n

def checkPoints (n : Nat) : Option Preference :=
  if h : 8 ≤ n ∧ n ≤ 36 then some (.points n h) else none

/-- Input after Rust's trim. Unsigned decimal permits one leading plus and leading zeros.
    Every value too large for u16 is also outside the accepted interval. -/
def parse (text : String) : Option Preference :=
  if text = "system" then some .system
  else
    let digits := match text.toList with
      | '+' :: rest => rest
      | chars => chars
    if digits.isEmpty || !digits.all Char.isDigit then none
    else checkPoints (digits.foldl (fun n c => 10 * n + (c.toNat - '0'.toNat)) 0)

theorem accepts_exactly (n : Nat) :
    (checkPoints n).isSome = true ↔ 8 ≤ n ∧ n ≤ 36 := by
  unfold checkPoints
  split <;> simp_all

def defaultPoints : Nat := 16

/-- A missing setting requests the default. Explicit system removes the size override. -/
def resolve : Option Preference → Option Nat
  | none => some defaultPoints
  | some p => p.size

theorem resolved_bounds (setting : Option Preference) (n : Nat)
    (h : resolve setting = some n) : 8 ≤ n ∧ n ≤ 36 := by
  match setting with
  | none => simp [resolve, defaultPoints] at h; omega
  | some .system => simp [resolve, Preference.size] at h
  | some (.points x valid) => simp [resolve, Preference.size] at h; omega

/-- Requested point size in the classic console, before DPI rounding and OS calls. -/
def initialConsole (original : Nat) (setting : Option Preference) : Nat :=
  match setting with
  | none => max original defaultPoints
  | some p => p.size.getD original

theorem default_never_shrinks (original : Nat) :
    original ≤ initialConsole original none := Nat.le_max_left _ _

theorem system_restores (original : Nat) :
    initialConsole original (some .system) = original := rfl

theorem explicit_size_wins (original n : Nat) (valid : 8 ≤ n ∧ n ≤ 36) :
    initialConsole original (some (.points n valid)) = n := rfl

/-- The model preserves the spelling because Save setup compares raw settings. -/
structure Entry where
  text : String
  value : Preference
  checked : parse text = some value

/-- Validation stages a new value only when parsing succeeds. -/
def submit (old : Option Entry) (text : String) : Option Entry :=
  match h : parse text with
  | none => old
  | some p => some ⟨text, p, h⟩

theorem invalid_preserves (old : Option Entry) (text : String) (h : parse text = none) :
    submit old text = old := by
  unfold submit
  split <;> simp_all

/-- Saving may request a profile update. The outer option distinguishes skipping a
    write from writing the system preference. Profile I/O itself can still fail. -/
def profileWrite (windowsTerminal yamlSaved : Bool) (old new : Option Entry) :
    Option (Option Nat) :=
  if yamlSaved && windowsTerminal && (old.map Entry.text != new.map Entry.text) then
    some (resolve (new.map Entry.value))
  else none

theorem profile_write_iff (wt ok : Bool) (old new : Option Entry) :
    (profileWrite wt ok old new).isSome = true ↔
      ok = true ∧ wt = true ∧ old.map Entry.text ≠ new.map Entry.text := by
  simp [profileWrite, and_assoc]

theorem failed_save_skips_profile (wt : Bool) (old new : Option Entry) :
    profileWrite wt false old new = none := by simp [profileWrite]

theorem unchanged_skips_profile (wt ok : Bool) (entry : Option Entry) :
    profileWrite wt ok entry entry = none := by simp [profileWrite]

theorem invalid_skips_profile (wt : Bool) (saved : Option Entry) (text : String)
    (h : parse text = none) : profileWrite wt true saved (submit saved text) = none := by
  rw [invalid_preserves saved text h, unchanged_skips_profile]

theorem changed_profile_size (saved : Option Entry) (text : String) (p : Preference)
    (accepted : parse text = some p) (changed : saved.map Entry.text ≠ some text) :
    profileWrite true true saved (submit saved text) = some p.size := by
  unfold submit
  split <;> simp_all [profileWrite, resolve]

end FFM.Font
