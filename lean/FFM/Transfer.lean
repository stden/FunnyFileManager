import FFM.Placement

/-!
A single regular source, a typed name without a trailing separator and a
regular file at that name when F5/F6 asks. No case-only rename or self-copy.
The destination can change while the dialog is open. We model successful I/O.
-/
namespace FFM.Transfer

open FFM.Clashes FFM.Placement

inductive Snapshot where
  | file | absent | directoryWithChild | directoryWithoutChild
  deriving DecidableEq, Repr

inductive Target where
  | typed | child
  deriving DecidableEq, Repr

inductive Effect where
  | create (target : Target)
  | existing (target : Target) (decision : Decision)
  | cancel
  deriving DecidableEq, Repr

/-- Destination::parse and Destination::for_source run again at transfer time. -/
def resolveTarget : Snapshot → Target × Bool
  | .file => (.typed, true)
  | .absent => (.typed, false)
  | .directoryWithChild => (.child, true)
  | .directoryWithoutChild => (.child, false)

/-- In src/ops/file/dialog.rs, for_source looks up the answer by source alone.
    copy_one calls place directly when the recomputed name is free. -/
def replay (choice : Choice) (now : Snapshot) : Effect :=
  let (target, taken) := resolveTarget now
  if taken then .existing target (plan choice.policy { shape := .singles })
  else .create target

/-- Two expectations for this individual file, distinct from a batch default.
    A skipped item stays put. Overwrite applies only to the path shown. -/
def respectsAnswer : Choice → Effect → Bool
  | _, .cancel => true
  | .skip, .existing _ .skip => true
  | .skip, _ => false
  | .overwrite, .existing .child .replace => false
  | _, _ => true

def changes : List Snapshot :=
  [.file, .absent, .directoryWithChild, .directoryWithoutChild]

def violations (choice : Choice) : List Snapshot :=
  changes.filter fun now => !respectsAnswer choice (replay choice now)

theorem skip_counterexamples :
    violations .skip = [.absent, .directoryWithoutChild] := by decide

theorem overwrite_counterexample :
    violations .overwrite = [.directoryWithChild] ∧
    replay .overwrite .directoryWithChild = .existing .child .replace := by decide

/-- F6 removes a single source after a successful transfer to a free name. -/
def removesSource (move : Bool) : Effect → Bool
  | .create _ | .existing _ .replace | .existing _ .beside => move
  | _ => false

theorem skipped_move_removes_source :
    removesSource true (replay .skip .absent) = true := by decide

/-- A candidate rule for this single-file dialog. A change in the binding of
    the typed path invalidates the question. No filesystem atomicity is assumed. -/
def guarded (choice : Choice) (now : Snapshot) : Effect :=
  if now = .file then replay choice now else .cancel

theorem guarded_respects_answer (choice : Choice) (now : Snapshot) :
    respectsAnswer choice (guarded choice now) = true := by
  cases choice <;> cases now <;> decide

theorem guarded_skip_keeps_source (move : Bool) (now : Snapshot) :
    removesSource move (guarded .skip now) = false := by
  cases now <;> cases move <;> decide

end FFM.Transfer
