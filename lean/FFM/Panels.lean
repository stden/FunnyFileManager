import Std

/-!
Panel focus and visibility in `src/ops/panels.rs`, `src/models/app/panels.rs`
and `src/models/panelview.rs`. This model starts at the panel command layer.
The dispatcher handles multi-column cursor movement before side selection.
Ctrl+O and status messages are outside this model.
-/
namespace FFM.Panels

inductive Side where
  | left
  | right
  deriving DecidableEq, Repr

def Side.other : Side → Side
  | .left => .right
  | .right => .left

inductive Shown where
  | both
  | leftOnly
  | rightOnly
  deriving DecidableEq, Repr

def Shown.shows : Shown → Side → Bool
  | .both, _ | .leftOnly, .left | .rightOnly, .right => true
  | _, _ => false

def Shown.toggled : Shown → Side → Shown
  | .both, .left => .rightOnly
  | .both, .right => .leftOnly
  | .leftOnly, .right | .rightOnly, .left => .both
  | only, _ => only

structure State where
  shown : Shown
  active : Side
  /-- Whether the two original panel contents have exchanged places. -/
  swapped : Bool := false
  deriving DecidableEq, Repr

def initial : State := { shown := .both, active := .left }

def Valid (s : State) : Prop := s.shown.shows s.active = true

inductive Command where
  | toggle (side : Side)
  | select (side : Side)
  | tab
  | swap
  deriving DecidableEq, Repr

def step (s : State) : Command → State
  | .toggle side =>
    let next := s.shown.toggled side
    if next = s.shown then s
    else { s with shown := next, active := if next.shows s.active then s.active else s.active.other }
  | .select side => if s.shown.shows side then { s with active := side } else s
  | .tab => if s.shown = .both then { s with active := s.active.other } else s
  | .swap => if s.shown = .both then { s with swapped := !s.swapped } else s

def run (s : State) : List Command → State
  | [] => s
  | cmd :: rest => run (step s cmd) rest

theorem step_preserves (s : State) (cmd : Command) (h : Valid s) : Valid (step s cmd) := by
  rcases s with ⟨shown, active, swapped⟩
  match cmd with
  | .toggle side | .select side =>
    cases shown <;> cases active <;> cases side <;>
      simp_all [Valid, step, Shown.shows, Shown.toggled, Side.other]
  | .tab | .swap =>
    cases shown <;> cases active <;> simp_all [Valid, step, Shown.shows, Side.other]

theorem run_preserves (s : State) (commands : List Command) (h : Valid s) :
    Valid (run s commands) := by
  induction commands generalizing s with
  | nil => exact h
  | cons cmd rest ih => exact ih _ (step_preserves s cmd h)

/-- Fullscreen temporarily gives the active panel both halves of the display. -/
def onScreen (s : State) (fullscreen : Bool) : Shown :=
  match fullscreen, s.active with
  | false, _ => s.shown
  | true, .left => .leftOnly
  | true, .right => .rightOnly

theorem active_on_screen (commands : List Command) (fullscreen : Bool) :
    let s := run initial commands
    (onScreen s fullscreen).shows s.active = true := by
  have h := run_preserves initial commands (by rfl)
  generalize run initial commands = s at *
  cases fullscreen with
  | false => exact h
  | true => cases ha : s.active <;> simp [onScreen, ha, Shown.shows]

theorem hidden_swap_ignored (s : State) (h : s.shown ≠ .both) : step s .swap = s := by
  simp [step, h]

/-- Toggling the active panel twice restores visibility but transfers focus. -/
theorem double_toggle_counterexample :
    let result := run initial [.toggle .left, .toggle .left]
    result.shown = initial.shown ∧ result.active ≠ initial.active := by decide

-- Mirrors src/ops/panels/tests/{toggling,hidden_panel_keys}.rs.
example : run initial [.toggle .right, .tab, .select .right, .swap, .toggle .left] =
    { shown := .leftOnly, active := .left } := by decide

example : run initial [.toggle .left, .select .left, .tab] =
    { shown := .rightOnly, active := .right } := by decide

example : run initial [.toggle .right, .toggle .right, .tab, .swap] =
    { shown := .both, active := .right, swapped := true } := by decide

end FFM.Panels
