import FFM.Panels

/-!
The Left and Right menus configure their respective panel
(`docs/knowledge-base/07-core-features/main-menu.md`). Model just the successful
view-mode action, with the default Full mode and the first menu row, Brief.
-/
namespace FFM.Panels

inductive MenuMode where
  | full
  | brief
  deriving DecidableEq, Repr

/-- `ops/menu.rs` selects the heading's side and unconditionally queues the row.
    `application/dispatch/actions.rs` sets the view of whichever side is active. -/
def menuView (s : State) (before : Side → MenuMode) (heading : Side)
    (mode : MenuMode) : Side → MenuMode :=
  let selected := step s (.select heading)
  fun side => if side = selected.active then mode else before side

/-- Ctrl+F2, F9, Alt+R, Enter (Right → Brief). Focus stays on the visible
    left panel, but the Right menu changes the left panel's mode. -/
theorem hidden_menu_counterexample :
    let s := run initial [.toggle .right]
    let before := fun _ : Side => MenuMode.full
    let after := menuView s before .right .brief
    s.shown = .leftOnly ∧ (step s (.select .right)).active = .left ∧
      after .right = before .right ∧ after Side.right.other ≠ before Side.right.other := by decide

/-- Candidate fix for view rows only. Panel On/Off must still be able to
    restore a hidden side. -/
def guardedMenuView (s : State) (before : Side → MenuMode) (heading : Side)
    (mode : MenuMode) : Side → MenuMode :=
  if s.shown.shows heading then menuView s before heading mode else before

theorem guarded_menu_preserves_other (s : State) (before : Side → MenuMode)
    (heading : Side) (mode : MenuMode) :
    guardedMenuView s before heading mode heading.other = before heading.other := by
  by_cases h : s.shown.shows heading = true
  · cases heading <;> simp [guardedMenuView, menuView, step, Side.other, h]
  · simp [guardedMenuView, h]

theorem guarded_menu_applies_when_shown (s : State) (before : Side → MenuMode)
    (heading : Side) (mode : MenuMode) (h : s.shown.shows heading = true) :
    guardedMenuView s before heading mode heading = mode := by
  simp [guardedMenuView, menuView, step, h]

end FFM.Panels
