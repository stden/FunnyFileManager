/-
  Formal specification and machine-checked proofs for scroll offsets and
  `visible_window` (`src/scroll.rs` and `src/scroll/window.rs`).
-/

namespace FunnyFileManager.Scroll

def scrollDown (pos lines last : Nat) : Nat :=
  min (pos + lines) last

def scrollUp (pos lines : Nat) : Nat :=
  pos - lines

def maxScroll (lineCount page : Nat) : Nat :=
  lineCount - page

def visibleWindow (len rows offset : Nat) (selected : Option Nat) : Nat × Nat :=
  if len = 0 ∨ rows = 0 then
    (0, 0)
  else
    let s0 := min offset (len - 1)
    let s1 :=
      match selected with
      | some sel =>
        if sel < len then
          if sel < s0 then sel
          else if sel ≥ s0 + rows then (sel + 1) - rows
          else s0
        else
          s0
      | none => s0
    let start := min s1 (len - rows)
    (start, min (start + rows) len)

theorem scrollDown_le_last (pos lines last : Nat) :
    scrollDown pos lines last ≤ last := by
  unfold scrollDown
  omega

theorem scrollUp_le (pos lines : Nat) :
    scrollUp pos lines ≤ pos := by
  unfold scrollUp
  omega

theorem scrollUp_zero (lines : Nat) :
    scrollUp 0 lines = 0 := by
  unfold scrollUp
  omega

theorem visibleWindow_empty_len (rows offset : Nat) (selected : Option Nat) :
    visibleWindow 0 rows offset selected = (0, 0) := by
  unfold visibleWindow
  simp

theorem visibleWindow_empty_rows (len offset : Nat) (selected : Option Nat) :
    visibleWindow len 0 offset selected = (0, 0) := by
  unfold visibleWindow
  simp

theorem visibleWindow_valid_bounds (len rows offset : Nat) (selected : Option Nat) :
    let w := visibleWindow len rows offset selected
    w.1 ≤ w.2 ∧ w.2 ≤ len := by
  unfold visibleWindow
  by_cases hempty : len = 0 ∨ rows = 0
  · simp [hempty]
  · simp only [hempty, ↓reduceIte]
    omega

theorem visibleWindow_len_le_rows (len rows offset : Nat) (selected : Option Nat) :
    let w := visibleWindow len rows offset selected
    w.2 - w.1 ≤ rows := by
  unfold visibleWindow
  by_cases hempty : len = 0 ∨ rows = 0
  · simp [hempty]
  · simp only [hempty, ↓reduceIte]
    omega

theorem visibleWindow_short_list (len rows offset : Nat) (selected : Option Nat)
    (hpos : 0 < len) (hshort : len ≤ rows) :
    visibleWindow len rows offset selected = (0, len) := by
  unfold visibleWindow
  have hne : ¬(len = 0 ∨ rows = 0) := by omega
  simp only [hne, ↓reduceIte]
  have hsub : len - rows = 0 := by omega
  simp [hsub]
  omega

theorem visibleWindow_contains_selected (len rows offset s : Nat)
    (hrows : 0 < rows) (hs : s < len) :
    let w := visibleWindow len rows offset (some s)
    w.1 ≤ s ∧ s < w.2 := by
  unfold visibleWindow
  have hne : ¬(len = 0 ∨ rows = 0) := by omega
  simp only [hne, ↓reduceIte, hs, ↓reduceIte]
  split
  · omega
  · split <;> omega

theorem visibleWindow_fills_viewport (len rows offset : Nat) (selected : Option Nat)
    (hfit : rows ≤ len) :
    let w := visibleWindow len rows offset selected
    w.2 - w.1 = rows := by
  unfold visibleWindow
  by_cases hempty : len = 0 ∨ rows = 0
  · simp only [hempty, ↓reduceIte]
    omega
  · simp only [hempty, ↓reduceIte]
    omega

end FunnyFileManager.Scroll
