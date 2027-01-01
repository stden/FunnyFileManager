/-
  Formal specification and machine-checked proofs for the large-file viewer
  line-checkpoint index (`src/models/viewer/window.rs`).
-/

namespace FunnyFileManager.WindowIndex

structure Checkpoint where
  line : Nat
  offset : Nat
  deriving Repr, DecidableEq

inductive Ordered : List Checkpoint → Prop where
  | nil : Ordered []
  | single (c : Checkpoint) : Ordered [c]
  | cons (c₁ c₂ : Checkpoint) (rest : List Checkpoint)
      (hl : c₁.line < c₂.line) (ho : c₁.offset ≤ c₂.offset)
      (ht : Ordered (c₂ :: rest)) : Ordered (c₁ :: c₂ :: rest)

def Bounded (cps : List Checkpoint) (size : Nat) : Prop :=
  ∀ c ∈ cps, c.offset ≤ size

def ValidTable (cps : List Checkpoint) (size : Nat) : Prop :=
  cps.head? = some ⟨0, 0⟩ ∧ Ordered cps ∧ Bounded cps size

def checkpointBeforeAux (best : Checkpoint) (cps : List Checkpoint) (target : Nat) : Checkpoint :=
  match cps with
  | [] => best
  | c :: rest =>
    if c.line ≤ target then checkpointBeforeAux c rest target
    else best

def checkpointBefore (cps : List Checkpoint) (target : Nat) : Checkpoint :=
  checkpointBeforeAux ⟨0, 0⟩ cps target

def endOffsetAfter (cps : List Checkpoint) (endLine size : Nat) : Nat :=
  match cps with
  | [] => size
  | c :: rest =>
    if endLine < c.line then c.offset
    else endOffsetAfter rest endLine size

def countTotalLines (newlines : Nat) (seenAny : Bool) (size : Nat) (trailingNl : Bool) : Nat :=
  if !seenAny || size == 0 then 1
  else if trailingNl then max newlines 1
  else newlines + 1

private theorem checkpointBeforeAux_le_target (best : Checkpoint) (cps : List Checkpoint)
    (target : Nat) (hbest : best.line ≤ target) :
    (checkpointBeforeAux best cps target).line ≤ target := by
  induction cps generalizing best with
  | nil => exact hbest
  | cons c rest ih =>
    unfold checkpointBeforeAux
    split
    · exact ih c ‹c.line ≤ target›
    · exact hbest

theorem checkpointBefore_le_target (cps : List Checkpoint) (target : Nat) :
    (checkpointBefore cps target).line ≤ target :=
  checkpointBeforeAux_le_target ⟨0, 0⟩ cps target (Nat.zero_le target)

private theorem checkpointBeforeAux_offset_le_size (best : Checkpoint) (cps : List Checkpoint)
    (target size : Nat) (hbest : best.offset ≤ size) (hbd : Bounded cps size) :
    (checkpointBeforeAux best cps target).offset ≤ size := by
  induction cps generalizing best with
  | nil => exact hbest
  | cons c rest ih =>
    unfold checkpointBeforeAux
    split
    · exact ih c (hbd c (by simp)) (fun x hx => hbd x (by simp [hx]))
    · exact hbest

theorem checkpointBefore_offset_le_size (cps : List Checkpoint) (target size : Nat)
    (hbd : Bounded cps size) :
    (checkpointBefore cps target).offset ≤ size :=
  checkpointBeforeAux_offset_le_size ⟨0, 0⟩ cps target size (Nat.zero_le size) hbd

theorem endOffsetAfter_le_size (cps : List Checkpoint) (endLine size : Nat)
    (hbd : Bounded cps size) :
    endOffsetAfter cps endLine size ≤ size := by
  induction cps with
  | nil => exact Nat.le_refl size
  | cons c rest ih =>
    unfold endOffsetAfter
    split
    · exact hbd c (by simp)
    · exact ih (fun x hx => hbd x (by simp [hx]))

private theorem ordered_head_offset_le (c : Checkpoint) (rest : List Checkpoint)
    (hord : Ordered (c :: rest)) :
    ∀ x ∈ rest, c.offset ≤ x.offset := by
  induction rest generalizing c with
  | nil => intro _ hx; cases hx
  | cons c₂ rs ih =>
    cases hord with
    | cons _ _ _ _ ho ht =>
      intro x hx
      simp only [List.mem_cons] at hx
      rcases hx with rfl | hx
      · exact ho
      · exact Nat.le_trans ho (ih c₂ ht x hx)

private theorem best_le_endOffsetAfter (best : Checkpoint) (cps : List Checkpoint)
    (endLine size : Nat) (hbest_size : best.offset ≤ size)
    (hbest_le : ∀ x ∈ cps, best.offset ≤ x.offset) :
    best.offset ≤ endOffsetAfter cps endLine size := by
  induction cps with
  | nil => exact hbest_size
  | cons c rest ih =>
    unfold endOffsetAfter
    split
    · exact hbest_le c (by simp)
    · exact ih (fun x hx => hbest_le x (by simp [hx]))

private theorem checkpointBeforeAux_offset_le_end (best : Checkpoint) (cps : List Checkpoint)
    (startLine endLine size : Nat) (hstart : startLine ≤ endLine)
    (hbd : Bounded cps size) (hbest_size : best.offset ≤ size)
    (hbest_le : ∀ x ∈ cps, best.offset ≤ x.offset)
    (hord : Ordered cps) :
    (checkpointBeforeAux best cps startLine).offset ≤ endOffsetAfter cps endLine size := by
  induction cps generalizing best with
  | nil => exact hbest_size
  | cons c rest ih =>
    unfold checkpointBeforeAux endOffsetAfter
    have hrest_ord : Ordered rest := by
      cases hord with
      | single _ => exact Ordered.nil
      | cons _ _ _ _ _ ht => exact ht
    have hrest_bd : Bounded rest size := fun x hx => hbd x (by simp [hx])
    by_cases hs : c.line ≤ startLine
    · have hne : ¬ (endLine < c.line) := by omega
      simp only [hs, ↓reduceIte, hne]
      have hle_rest : ∀ x ∈ rest, c.offset ≤ x.offset := ordered_head_offset_le c rest hord
      exact ih c hrest_bd (hbd c (by simp)) hle_rest hrest_ord
    · simp only [hs, ↓reduceIte]
      split
      · exact hbest_le c (by simp)
      · exact best_le_endOffsetAfter best rest endLine size hbest_size
          (fun x hx => hbest_le x (by simp [hx]))

theorem window_range_ordered (cps : List Checkpoint) (size startLine endLine : Nat)
    (hvalid : ValidTable cps size) (hstart : startLine ≤ endLine) :
    (checkpointBefore cps startLine).offset ≤ endOffsetAfter cps endLine size := by
  rcases hvalid with ⟨_, hord, hbd⟩
  exact checkpointBeforeAux_offset_le_end ⟨0, 0⟩ cps startLine endLine size
    hstart hbd (Nat.zero_le size) (fun _ _ => Nat.zero_le _) hord

theorem countTotalLines_pos (newlines : Nat) (seenAny : Bool) (size : Nat) (trailingNl : Bool) :
    1 ≤ countTotalLines newlines seenAny size trailingNl := by
  unfold countTotalLines
  split
  · omega
  · split <;> omega

theorem countTotalLines_empty (newlines : Nat) (seenAny : Bool) (size : Nat) (trailingNl : Bool)
    (h : seenAny = false ∨ size = 0) :
    countTotalLines newlines seenAny size trailingNl = 1 := by
  unfold countTotalLines
  rcases h with rfl | rfl <;> simp

end FunnyFileManager.WindowIndex
