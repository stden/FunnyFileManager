/-
  Formal specification and machine-checked proofs for directory merge guards
  and interrupted archive staging recovery
  (`src/ops/file/merge/tracking.rs` and `src/ops/archive/extract/destination.rs`).
-/

namespace FunnyFileManager.MergeGuard

def isPrefixOf : List String → List String → Bool
  | [], _ => true
  | _ :: _, [] => false
  | x :: xs, y :: ys => decide (x = y) && isPrefixOf xs ys

inductive GuardError where
  | leadsIntoCopy
  | symlinkLoop
  deriving DecidableEq, Repr

def checkPath
    (entered : List (List String))
    (output : Option (List String))
    (real : List String) : Except GuardError (List String) :=
  let intoOutput :=
    match output with
    | some out => isPrefixOf out real || isPrefixOf real out
    | none => false
  if intoOutput then
    .error .leadsIntoCopy
  else if entered.any (fun openPath => isPrefixOf real openPath) then
    .error .symlinkLoop
  else
    .ok real

inductive ReportedError where
  | partialMerge
  | other
  deriving DecidableEq, Repr

def reportError (published isCancel : Bool) : ReportedError :=
  if published && isCancel then .partialMerge else .other

inductive PublishResult where
  | ok
  | partialMerge
  | otherErr
  deriving DecidableEq, Repr

inductive FinishOutcome where
  | ok
  | recoveryKeepStaging
  | plainErr
  deriving DecidableEq, Repr

def archiveFinish : PublishResult → FinishOutcome
  | .ok => .ok
  | .partialMerge => .recoveryKeepStaging
  | .otherErr => .plainErr

theorem isPrefixOf_refl (p : List String) : isPrefixOf p p = true := by
  induction p with
  | nil => rfl
  | cons x xs ih => simp [isPrefixOf, ih]

theorem checkPath_rejects_self_output
    (entered : List (List String)) (out : List String) :
    checkPath entered (some out) out = .error .leadsIntoCopy := by
  unfold checkPath
  simp [isPrefixOf_refl]

theorem checkPath_rejects_descendant_of_output
    (entered : List (List String)) (out real : List String)
    (h : isPrefixOf out real = true) :
    checkPath entered (some out) real = .error .leadsIntoCopy := by
  unfold checkPath
  simp [h]

theorem checkPath_rejects_ancestor_of_output
    (entered : List (List String)) (out real : List String)
    (h : isPrefixOf real out = true) :
    checkPath entered (some out) real = .error .leadsIntoCopy := by
  unfold checkPath
  simp [h]

theorem checkPath_rejects_symlink_loop
    (entered : List (List String)) (openPath real : List String)
    (hmem : openPath ∈ entered) (hpre : isPrefixOf real openPath = true) :
    checkPath entered none real = .error .symlinkLoop := by
  unfold checkPath
  have hany : entered.any (fun p => isPrefixOf real p) = true := by
    rw [List.any_eq_true]
    exact ⟨openPath, hmem, hpre⟩
  simp [hany]

theorem reportError_partial_iff (published isCancel : Bool) :
    reportError published isCancel = .partialMerge ↔
      published = true ∧ isCancel = true := by
  cases published <;> cases isCancel <;> simp [reportError]

theorem archiveFinish_preserves_staging_on_partial :
    archiveFinish .partialMerge = .recoveryKeepStaging := rfl

end FunnyFileManager.MergeGuard
