/-
  Formal specification and machine-checked proofs for Far-style file mask
  semantics and suffix matching (`src/mask.rs`).
-/

namespace FunnyFileManager.Mask

def maskMatches (includeEmpty excludeEmpty includeHit excludeHit : Bool) : Bool :=
  if includeEmpty && excludeEmpty then
    false
  else if excludeHit then
    false
  else
    includeEmpty || includeHit

def endsWith (name suffix : List Char) : Bool :=
  decide (suffix.length ≤ name.length ∧ name.drop (name.length - suffix.length) = suffix)

theorem empty_mask_matches_nothing (ih eh : Bool) :
    maskMatches true true ih eh = false := by
  cases ih <;> cases eh <;> rfl

theorem exclude_always_wins (ie ee ih : Bool) :
    maskMatches ie ee ih true = false := by
  cases ie <;> cases ee <;> cases ih <;> rfl

theorem exclude_only_matches_non_excluded (ih eh : Bool) :
    maskMatches true false ih eh = !eh := by
  cases ih <;> cases eh <;> rfl

theorem include_and_exclude_iff (ee ih eh : Bool) :
    maskMatches false ee ih eh = true ↔ ih = true ∧ eh = false := by
  cases ee <;> cases ih <;> cases eh <;> simp [maskMatches]

theorem endsWith_append (pfx sfx : List Char) :
    endsWith (pfx ++ sfx) sfx = true := by
  unfold endsWith
  simp

end FunnyFileManager.Mask
