import FFM.Cursor

/-!
# Panel geometry counterexamples

Rows are zero-based from the top of the terminal. The panel occupies the space
between a one-line menu and a two-line footer (`src/ui/panel_view.rs`).
Assume the panel is visible and the listing fills every available row.
-/
namespace FFM.Geometry

inductive Panel where
  | tree
  | netbox

-- src/ui/tree.rs omits the heading that src/ui/sessions.rs::frame draws
-- for both the sessions list and the remote directory (src/ui/remote.rs).
def header : Panel → Nat
  | .tree => 0
  | .netbox => 1

def drawnRows (kind : Panel) (height : Nat) : Nat :=
  (height - 3) - 2 - 1 - header kind

def drawnAt (kind : Panel) (height y : Nat) : Option Nat :=
  let first := 2 + header kind
  if first ≤ y ∧ y < first + drawnRows kind height then some (y - first) else none

-- src/popup/{tree,sessions,remote}.rs use src/ui/layout.rs::panel_page_size,
-- which reserves space for the file panel's header, separator and info row.
def keyPage (height : Nat) : Nat := max 1 (height - (3 + 2 + 3))

-- From Home in a nonempty listing, src/models/{tree/cursor,row_cursor}.rs
-- clamp a positive page to the last row in the same way as the file cursor.
def pageDown (rows size : Nat) : Option Nat :=
  FFM.Cursor.step rows (some 0) (.pageDown size)

-- Only Tree overrides src/mouse.rs::panel_target with its own hit test in
-- src/application/dispatch/panel_mouse.rs::tree_target.
def mouseAt (kind : Panel) (height y : Nat) : Option Nat :=
  let panelHeight := height - 3
  let row := y - 1
  match kind with
  | .tree =>
    if 3 < panelHeight ∧ 1 ≤ row ∧ row + 2 < panelHeight then some (row - 1) else none
  | .netbox =>
    if 2 ≤ row ∧ row ≤ panelHeight - 4 then some (row - 2) else none

theorem page_shortfall (h : Nat) (tall : 9 ≤ h) :
    drawnRows .tree h = keyPage h + 2 ∧ drawnRows .netbox h = keyPage h + 1 := by
  simp only [drawnRows, header, keyPage]
  omega

theorem tree_mouse_matches (h y : Nat) :
    mouseAt .tree h y = drawnAt .tree h y := by
  simp only [mouseAt, drawnAt, header, drawnRows, Nat.sub_sub]
  split <;> split <;> first | rfl | omega

theorem netbox_mouse_misses_only_last (h y : Nat) (tall : 8 ≤ h) :
    mouseAt .netbox h y ≠ drawnAt .netbox h y ↔ y = h - 5 := by
  simp only [mouseAt, drawnAt, header, drawnRows, Nat.sub_sub]
  split <;> split <;> simp <;> omega

theorem netbox_last_row (h : Nat) (tall : 8 ≤ h) :
    drawnAt .netbox h (h - 5) = some (drawnRows .netbox h - 1) ∧
    mouseAt .netbox h (h - 5) = none := by
  simp only [mouseAt, drawnAt, header, drawnRows]
  constructor <;> split <;> simp <;> omega

theorem tree_page_counterexample :
    drawnRows .tree 24 = 18 ∧ pageDown 19 (keyPage 24) = some 16 ∧
    pageDown 19 (drawnRows .tree 24) = some 18 := by decide

theorem netbox_page_counterexample :
    drawnRows .netbox 24 = 17 ∧ pageDown 18 (keyPage 24) = some 16 ∧
    pageDown 18 (drawnRows .netbox 24) = some 17 := by decide

theorem netbox_mouse_counterexample :
    drawnAt .netbox 24 19 = some 16 ∧ mouseAt .netbox 24 19 = none := by decide

end FFM.Geometry
