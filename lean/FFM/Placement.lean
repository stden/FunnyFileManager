import FFM.Clashes

/-! Policy dispatch for an occupied name in src/ops/file/placement.rs.
    The inputs are observations. A planned action can still fail during I/O. -/
namespace FFM.Placement

open FFM.Clashes

inductive Pair where
  | singles | folders | mixed
  deriving DecidableEq, Repr

structure Facts where
  shape : Pair
  caseOnlyMove : Bool := false
  sameEntry : Bool := false
  destinationHoldsSource : Bool := false
  sourceTime : Option Int := none
  destinationTime : Option Int := none
  deriving Repr

inductive Decision where
  | rename | skip | reject | beside | merge | replace
  deriving DecidableEq, Repr

/-- FFM treats missing metadata as eligible for OnlyNewer. -/
def newer (f : Facts) : Bool :=
  match f.sourceTime, f.destinationTime with
  | some src, some dst => decide (src > dst)
  | _, _ => true

def plan (p : Policy) (f : Facts) : Decision :=
  if f.caseOnlyMove then .rename
  else if f.shape != .folders && (p == .skip || (p == .onlyNewer && !newer f)) then .skip
  else if f.sameEntry then .reject
  else if p = .ask then .beside
  else match f.shape with
    | .mixed => .reject
    | .folders => if f.destinationHoldsSource then .reject else .merge
    | .singles => .replace

theorem replace_iff (p : Policy) (f : Facts) :
    plan p f = .replace ↔
      f.caseOnlyMove = false ∧ f.shape = .singles ∧ f.sameEntry = false ∧
        (p = .overwrite ∨ (p = .onlyNewer ∧ newer f = true)) := by
  cases p <;> cases hs : f.shape <;>
    simp [plan, hs] <;> (repeat' split) <;> simp_all

theorem merge_iff (p : Policy) (f : Facts) :
    plan p f = .merge ↔
      f.caseOnlyMove = false ∧ f.shape = .folders ∧ f.sameEntry = false ∧
        p ≠ .ask ∧ f.destinationHoldsSource = false := by
  cases p <;> cases hs : f.shape <;>
    simp [plan, hs] <;> (repeat' split) <;> simp_all

theorem keep_both_never_replaces (f : Facts) :
    plan Choice.keepBoth.policy f ≠ .replace := by simp [replace_iff, Choice.policy]

theorem skip_never_replaces (f : Facts) :
    plan Choice.skip.policy f ≠ .replace := by simp [replace_iff, Choice.policy]

theorem only_newer_requires_later (f : Facts) (src dst : Int)
    (hs : f.sourceTime = some src) (hd : f.destinationTime = some dst)
    (h : plan .onlyNewer f = .replace) : src > dst := by
  simp [replace_iff, newer, hs, hd] at h
  exact h.2.2.2

-- Skip is evaluated on individual entries inside a folder merge.
example : plan .skip { shape := .folders } = .merge := by decide
example : plan .overwrite { shape := .folders, destinationHoldsSource := true } =
    .reject := by decide
example : plan .onlyNewer { shape := .singles, sourceTime := some 7, destinationTime := some 7 }
    = .skip := by decide
example : plan .onlyNewer { shape := .singles, sourceTime := some 7 } = .replace := by decide
example : plan .ask { shape := .mixed } = .beside := by decide
example : plan .skip { shape := .singles, caseOnlyMove := true } = .rename := by decide

end FFM.Placement
