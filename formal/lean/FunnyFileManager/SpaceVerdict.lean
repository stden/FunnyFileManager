/-
  Formal specification and machine-checked proofs for the Space analysis
  verdict classifier (`src/space_verdict.rs` and `src/space_verdict/labels.rs`).
-/

namespace FunnyFileManager.SpaceVerdict

inductive Link where | symlink | plain deriving DecidableEq, Repr
inductive Tracking where | tracked | untracked deriving DecidableEq, Repr
inductive Ignoring where | ignored | notIgnored deriving DecidableEq, Repr
inductive Holding where | gitMetadata | plain deriving DecidableEq, Repr
inductive SizeNote where | ordinary | large deriving DecidableEq, Repr

inductive GitFacts where
  | outside
  | insideGitDir
  | unreadable
  | entry (tracking : Tracking) (ignoring : Ignoring)
  deriving DecidableEq, Repr

structure EntryFacts where
  name : String
  bytes : Nat
  link : Link
  holding : Holding
  git : GitFacts
  deriving DecidableEq, Repr

inductive Regenerable where
  | cargoTarget | nodeModules | buildOutput | gradleCache
  | pythonBytecode | pytestCache | mypyCache | ruffCache
  deriving DecidableEq, Repr

def Regenerable.isCache : Regenerable → Bool
  | .pythonBytecode | .pytestCache | .mypyCache | .ruffCache => true
  | _ => false

inductive Keep where
  | gitMetadata | holdsGit | symlink | tracked
  deriving DecidableEq, Repr

inductive ReviewReason where
  | notUnderGit | notIgnored | ignoredNotCache | gitUnreadable
  deriving DecidableEq, Repr

inductive Verdict where
  | keep (reason : Keep)
  | safe (kind : Regenerable)
  | review (reason : ReviewReason) (size : SizeNote)
  deriving DecidableEq, Repr

def largeBytes : Nat := 100 * 1024 * 1024

def sizeNote (bytes : Nat) : SizeNote :=
  if bytes > largeBytes then .large else .ordinary

def regenerable : String → Option Regenerable
  | "target" => some .cargoTarget
  | "node_modules" => some .nodeModules
  | "dist" | "build" => some .buildOutput
  | ".gradle" => some .gradleCache
  | "__pycache__" => some .pythonBytecode
  | ".pytest_cache" => some .pytestCache
  | ".mypy_cache" => some .mypyCache
  | ".ruff_cache" => some .ruffCache
  | _ => none

def classify (facts : EntryFacts) : Verdict :=
  if facts.name = ".git" ∨ facts.git = .insideGitDir then
    .keep .gitMetadata
  else if facts.link = .symlink then
    .keep .symlink
  else if facts.holding = .gitMetadata then
    .keep .holdsGit
  else
    match facts.git with
    | .entry .tracked _ => .keep .tracked
    | .unreadable => .review .gitUnreadable (sizeNote facts.bytes)
    | .outside =>
      match regenerable facts.name with
      | some kind =>
        if kind.isCache then .safe kind else .review .notUnderGit (sizeNote facts.bytes)
      | none => .review .notUnderGit (sizeNote facts.bytes)
    | .entry .untracked .ignored =>
      match regenerable facts.name with
      | some kind => .safe kind
      | none => .review .ignoredNotCache (sizeNote facts.bytes)
    | .entry .untracked .notIgnored => .review .notIgnored (sizeNote facts.bytes)
    | .insideGitDir => .keep .gitMetadata

theorem git_dir_always_kept (f : EntryFacts) (h : f.name = ".git") :
    classify f = .keep .gitMetadata := by
  unfold classify; simp [h]

theorem inside_git_dir_always_kept (f : EntryFacts) (h : f.git = .insideGitDir) :
    classify f = .keep .gitMetadata := by
  unfold classify; simp [h]

theorem symlink_never_safe (f : EntryFacts) (h : f.link = .symlink) (k : Regenerable) :
    classify f ≠ .safe k := by
  unfold classify; split <;> simp

theorem holds_git_never_safe (f : EntryFacts) (h : f.holding = .gitMetadata) (k : Regenerable) :
    classify f ≠ .safe k := by
  unfold classify; split
  · simp
  · split <;> simp

theorem tracked_never_safe (f : EntryFacts) (ig : Ignoring)
    (h : f.git = .entry .tracked ig) (k : Regenerable) :
    classify f ≠ .safe k := by
  unfold classify; split
  · simp
  · split
    · simp
    · split <;> simp [h]

theorem unreadable_git_never_safe (f : EntryFacts)
    (h : f.git = .unreadable) (k : Regenerable) :
    classify f ≠ .safe k := by
  unfold classify; split
  · simp
  · split
    · simp
    · split <;> simp [h]

theorem not_ignored_never_safe (f : EntryFacts) (tr : Tracking)
    (h : f.git = .entry tr .notIgnored) (k : Regenerable) :
    classify f ≠ .safe k := by
  unfold classify; split
  · simp
  · split
    · simp
    · split
      · simp
      · cases tr <;> simp [h]

theorem outside_git_safe_implies_cache (f : EntryFacts) (k : Regenerable)
    (hgit : f.git = .outside) (hsafe : classify f = .safe k) :
    k.isCache = true := by
  unfold classify at hsafe
  split at hsafe
  · simp at hsafe
  · split at hsafe
    · simp at hsafe
    · split at hsafe
      · simp at hsafe
      · simp only [hgit] at hsafe
        cases hreg : regenerable f.name with
        | none => simp [hreg] at hsafe
        | some kind =>
          simp only [hreg] at hsafe
          split at hsafe
          · next hc => cases hsafe; exact hc
          · simp at hsafe

theorem safe_implies_plain_untracked (f : EntryFacts) (k : Regenerable)
    (hsafe : classify f = .safe k) :
    f.name ≠ ".git" ∧ f.link = .plain ∧ f.holding = .plain := by
  unfold classify at hsafe
  split at hsafe
  · simp at hsafe
  · next hnotgit =>
    split at hsafe
    · simp at hsafe
    · next hnotlink =>
      split at hsafe
      · simp at hsafe
      · next hnothold =>
        refine ⟨fun heq => hnotgit (Or.inl heq), ?_, ?_⟩
        · cases hl : f.link with
          | symlink => exact absurd hl hnotlink
          | plain => rfl
        · cases hh : f.holding with
          | gitMetadata => exact absurd hh hnothold
          | plain => rfl

end FunnyFileManager.SpaceVerdict
