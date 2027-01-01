/-
  Formal specification and machine-checked proofs for MCP path confinement
  and lexical normalization (`mcp/src/paths.rs`, `mcp/src/paths/lexical.rs`).
-/

namespace FunnyFileManager.PathConfinement

inductive Comp where
  | cur
  | parent
  | normal (name : String)
  deriving Repr, DecidableEq

def normalizeStep (acc : List String) (c : Comp) : List String :=
  match c with
  | .cur => acc
  | .parent => acc.tail
  | .normal name => name :: acc

def normalizeLexical (ps : List Comp) : List String :=
  (ps.foldl normalizeStep []).reverse

def isPrefix (root target : List String) : Bool :=
  match root, target with
  | [], _ => true
  | _ :: _, [] => false
  | r :: rs, t :: ts => (r == t) && isPrefix rs ts

def confine (root resolved : List String) : Option (List String) :=
  if isPrefix root resolved then some resolved else none

def resolveRelative (root : List String) (rel : List Comp) : Option (List String) :=
  confine root (normalizeLexical (root.map Comp.normal ++ rel))

def endsWithDot (raw : List Comp) : Bool :=
  match raw.reverse with
  | [] => true
  | .cur :: _ => true
  | .parent :: _ => true
  | .normal _ :: _ => false

private theorem foldl_normals (ps acc : List String) :
    (ps.map Comp.normal).foldl normalizeStep acc = ps.reverse ++ acc := by
  induction ps generalizing acc with
  | nil => rfl
  | cons p ps ih =>
    simp only [List.map_cons, List.foldl_cons, normalizeStep, List.reverse_cons]
    rw [ih (p :: acc), List.append_assoc]
    rfl

theorem normalizeLexical_normals_only (ps : List String) :
    normalizeLexical (ps.map Comp.normal) = ps := by
  unfold normalizeLexical
  rw [foldl_normals ps []]
  simp

theorem normalizeLexical_idempotent (ps : List Comp) :
    normalizeLexical ((normalizeLexical ps).map Comp.normal) = normalizeLexical ps :=
  normalizeLexical_normals_only (normalizeLexical ps)

theorem isPrefix_iff (r t : List String) :
    isPrefix r t = true ↔ ∃ tail, t = r ++ tail := by
  induction r generalizing t with
  | nil =>
    simp [isPrefix]
  | cons x xs ih =>
    cases t with
    | nil =>
      simp [isPrefix]
    | cons y ys =>
      simp only [isPrefix, Bool.and_eq_true, beq_iff_eq, ih, List.cons_append]
      constructor
      · rintro ⟨rfl, tail, rfl⟩
        exact ⟨tail, rfl⟩
      · rintro ⟨tail, h⟩
        injection h with h1 h2
        exact ⟨h1.symm, tail, h2⟩

theorem isPrefix_refl (r : List String) : isPrefix r r = true :=
  (isPrefix_iff r r).mpr ⟨[], by simp⟩

theorem confine_guarantees_prefix (root p q : List String)
    (h : confine root p = some q) :
    ∃ tail, q = root ++ tail := by
  unfold confine at h
  split at h
  · rename_i hp
    cases h
    exact (isPrefix_iff root p).mp hp
  · cases h

theorem confine_rejects_shorter (root p : List String) (h : p.length < root.length) :
    confine root p = none := by
  unfold confine
  split
  · rename_i hp
    obtain ⟨tail, rfl⟩ := (isPrefix_iff root p).mp hp
    simp only [List.length_append] at h
    omega
  · rfl

theorem confine_root_self (root : List String) : confine root root = some root := by
  unfold confine
  simp [isPrefix_refl]

theorem resolveRelative_never_escapes (root : List String) (rel : List Comp) (q : List String)
    (h : resolveRelative root rel = some q) :
    ∃ tail, q = root ++ tail :=
  confine_guarantees_prefix root _ q h

theorem endsWithDot_empty : endsWithDot [] = true := rfl

theorem endsWithDot_cur (xs : List Comp) : endsWithDot (xs ++ [.cur]) = true := by
  simp [endsWithDot]

theorem endsWithDot_parent (xs : List Comp) : endsWithDot (xs ++ [.parent]) = true := by
  simp [endsWithDot]

theorem endsWithDot_normal (xs : List Comp) (name : String) :
    endsWithDot (xs ++ [.normal name]) = false := by
  simp [endsWithDot]

end FunnyFileManager.PathConfinement
