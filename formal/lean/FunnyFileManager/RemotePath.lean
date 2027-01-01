/-
  Formal specification and machine-checked proofs for normalized absolute
  remote paths (`src/values/remote_path.rs`).
-/

namespace FunnyFileManager.RemotePath

def isValidSegment (s : String) : Bool :=
  !s.isEmpty && s != "." && s != ".." && !s.contains '/' && !s.contains '\x00'

abbrev RemotePath := List String

def root : RemotePath := []

def AllValid (p : RemotePath) : Prop :=
  ∀ s ∈ p, isValidSegment s = true

def isRoot (p : RemotePath) : Bool := p.isEmpty

def depth (p : RemotePath) : Nat := p.length

def join (p : RemotePath) (s : String) : Option RemotePath :=
  if isValidSegment s then some (p ++ [s]) else none

def parent (p : RemotePath) : Option RemotePath :=
  match p with
  | [] => none
  | _ :: _ => some p.dropLast

def parseParts (parts : List String) : Option RemotePath :=
  parts.foldlM join root

theorem isValidSegment_empty : isValidSegment "" = false := by native_decide

theorem isValidSegment_dot : isValidSegment "." = false := by native_decide

theorem isValidSegment_dotdot : isValidSegment ".." = false := by native_decide

theorem join_rejects_invalid (p : RemotePath) (s : String) (h : isValidSegment s = false) :
    join p s = none := by
  simp [join, h]

theorem join_rejects_empty (p : RemotePath) : join p "" = none :=
  join_rejects_invalid p "" isValidSegment_empty

theorem join_rejects_dot (p : RemotePath) : join p "." = none :=
  join_rejects_invalid p "." isValidSegment_dot

theorem join_rejects_dotdot (p : RemotePath) : join p ".." = none :=
  join_rejects_invalid p ".." isValidSegment_dotdot

theorem join_preserves_valid (p q : RemotePath) (s : String)
    (hp : AllValid p) (hj : join p s = some q) :
    AllValid q := by
  unfold join at hj
  split at hj
  · rename_i hs
    cases hj
    intro x hx
    simp only [List.mem_append, List.mem_singleton] at hx
    rcases hx with hx | rfl
    · exact hp x hx
    · exact hs
  · cases hj

theorem parent_root_none : parent root = none := rfl

private theorem dropLast_append_singleton {α : Type} (xs : List α) (x : α) :
    (xs ++ [x]).dropLast = xs := by
  induction xs with
  | nil => rfl
  | cons y ys ih =>
    cases ys with
    | nil => rfl
    | cons z zs =>
      simp only [List.cons_append, List.dropLast_cons_of_ne_nil (List.cons_ne_nil _ _)]
      congr 1

theorem parent_join_roundtrip (p q : RemotePath) (s : String) (hj : join p s = some q) :
    parent q = some p := by
  unfold join at hj
  split at hj
  · cases hj
    cases p with
    | nil => rfl
    | cons x xs =>
      simp only [List.cons_append, parent]
      congr 1
      exact dropLast_append_singleton (x :: xs) s
  · cases hj

theorem join_increases_depth (p q : RemotePath) (s : String) (hj : join p s = some q) :
    depth q = depth p + 1 := by
  unfold join at hj
  split at hj
  · cases hj
    simp [depth]
  · cases hj

theorem parent_decreases_depth (p q : RemotePath) (hp : parent p = some q) :
    depth q + 1 = depth p := by
  cases p with
  | nil => cases hp
  | cons x xs =>
    simp only [parent, Option.some.injEq] at hp
    cases hp
    simp only [depth, List.length_dropLast, List.length_cons]
    omega

theorem join_never_root (p q : RemotePath) (s : String) (hj : join p s = some q) :
    isRoot q = false := by
  unfold join at hj
  split at hj
  · cases hj
    cases p <;> rfl
  · cases hj

private theorem foldlM_join_preserves_valid (parts : List String) (acc res : RemotePath)
    (hacc : AllValid acc) (h : parts.foldlM join acc = some res) :
    AllValid res := by
  induction parts generalizing acc with
  | nil =>
    simp only [List.foldlM_nil, Option.pure_def, Option.some.injEq] at h
    exact h ▸ hacc
  | cons part rest ih =>
    simp only [List.foldlM_cons, Option.bind_eq_bind] at h
    cases hj : join acc part with
    | none => simp [hj] at h
    | some next =>
      simp only [hj, Option.bind_some] at h
      exact ih next (join_preserves_valid acc next part hacc hj) h

theorem parseParts_preserves_valid (parts : List String) (p : RemotePath)
    (h : parseParts parts = some p) :
    AllValid p :=
  foldlM_join_preserves_valid parts root p (fun _ hm => by cases hm) h

end FunnyFileManager.RemotePath
