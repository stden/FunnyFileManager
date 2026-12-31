/-
  Formal specification and machine-checked proofs for archive member listing
  safety checks (`src/ops/archive/members.rs`).
-/

namespace FunnyFileManager.ArchiveSafety

structure MemberEntry where
  leadingSep : Bool
  steps : List String
  hasColon : Bool
  deriving Repr, DecidableEq

structure DetailEntry where
  kind : Option Char
  modeChars : List Char
  deriving Repr, DecidableEq

def leavesDestination (isWindows : Bool) (m : MemberEntry) : Bool :=
  m.leadingSep || m.steps.any (· == "..") || (isWindows && m.hasColon)

def memberKindAllowed (k : Char) : Bool :=
  k == '-' || k == 'd' || k == '?'

def hasSetuid (d : DetailEntry) : Bool :=
  d.kind.isSome && (d.modeChars.contains 's' || d.modeChars.contains 'S')

def detailAllowed (d : DetailEntry) : Bool :=
  match d.kind with
  | none => true
  | some k => memberKindAllowed k && !hasSetuid d

def validateListing (isWindows : Bool) (names : List MemberEntry)
    (details : List DetailEntry) : Bool :=
  names.all (fun m => !leavesDestination isWindows m) && details.all detailAllowed

theorem leaves_leading_sep (w : Bool) (m : MemberEntry) (h : m.leadingSep = true) :
    leavesDestination w m = true := by
  simp [leavesDestination, h]

theorem leaves_parent_step (w : Bool) (m : MemberEntry) (h : ".." ∈ m.steps) :
    leavesDestination w m = true := by
  unfold leavesDestination
  have hany : m.steps.any (· == "..") = true :=
    List.any_eq_true.mpr ⟨"..", h, by simp⟩
  simp [hany]

theorem leaves_windows_colon (m : MemberEntry) (h : m.hasColon = true) :
    leavesDestination true m = true := by
  simp [leavesDestination, h]

theorem unix_colon_allowed (m : MemberEntry) (hl : m.leadingSep = false)
    (hp : ".." ∉ m.steps) :
    leavesDestination false m = false := by
  unfold leavesDestination
  have hany : m.steps.any (· == "..") = false := by
    cases heq : m.steps.any (· == "..") with
    | false => rfl
    | true =>
      obtain ⟨x, hx, hbeq⟩ := List.any_eq_true.mp heq
      have hx' : x = ".." := eq_of_beq hbeq
      exact absurd (hx' ▸ hx) hp
  simp [hl, hany]

theorem special_kinds_disallowed :
    memberKindAllowed 'l' = false ∧
    memberKindAllowed 'h' = false ∧
    memberKindAllowed 'p' = false ∧
    memberKindAllowed 's' = false ∧
    memberKindAllowed 'b' = false ∧
    memberKindAllowed 'c' = false := by
  decide

theorem validate_soundness (w : Bool) (names : List MemberEntry) (details : List DetailEntry)
    (h : validateListing w names details = true) :
    (∀ m ∈ names, leavesDestination w m = false) ∧
    (∀ d ∈ details, ∀ k, d.kind = some k → memberKindAllowed k = true) ∧
    (∀ d ∈ details, hasSetuid d = false) := by
  unfold validateListing at h
  simp only [Bool.and_eq_true, List.all_eq_true] at h
  rcases h with ⟨hnames, hdetails⟩
  refine ⟨?_, ?_, ?_⟩
  · intro m hm
    have := hnames m hm
    simpa using this
  · intro d hd k hk
    have hallowed := hdetails d hd
    simp only [detailAllowed, hk, Bool.and_eq_true] at hallowed
    exact hallowed.1
  · intro d hd
    have hallowed := hdetails d hd
    cases hk : d.kind with
    | none => simp [hasSetuid, hk]
    | some k =>
      simp only [detailAllowed, hk, Bool.and_eq_true, Bool.not_eq_true'] at hallowed
      exact hallowed.2

end FunnyFileManager.ArchiveSafety
