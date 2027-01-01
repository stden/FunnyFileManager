/-
  Formal specification and machine-checked proofs for measurement budgets
  and hard-link deduplication (`src/stats/budget.rs`).
-/

namespace FunnyFileManager.ByteBudget

inductive Stop where
  | entries
  | time
  | cancelled
  deriving Repr, DecidableEq

structure Budget where
  entries : Nat
  stop : Option Stop
  seen : List (Nat × Nat)
  deriving Repr, DecidableEq

structure FileFact where
  isFile : Bool
  nlink : Nat
  inode : Nat × Nat
  bytes : Nat
  deriving Repr, DecidableEq

def spend (b : Budget) (cancelled expired : Bool) : Bool × Budget :=
  if b.stop.isSome then
    (false, b)
  else if cancelled then
    (false, { b with stop := some .cancelled })
  else if b.entries == 0 then
    (false, { b with stop := some .entries })
  else if expired then
    (false, { b with stop := some .time })
  else
    (true, { b with entries := b.entries - 1 })

def spendCount (b : Budget) (steps : List (Bool × Bool)) : Nat :=
  match steps with
  | [] => 0
  | (c, t) :: rest =>
    let (ok, b') := spend b c t
    (if ok then 1 else 0) + spendCount b' rest

def firstNameOf (b : Budget) (f : FileFact) : Bool × Budget :=
  if !f.isFile || f.nlink < 2 then
    (true, b)
  else if b.seen.contains f.inode then
    (false, b)
  else
    (true, { b with seen := f.inode :: b.seen })

def accountFiles (b : Budget) (files : List FileFact) : Nat :=
  match files with
  | [] => 0
  | f :: rest =>
    let (ok, b') := firstNameOf b f
    (if ok then f.bytes else 0) + accountFiles b' rest

def rawBytes (files : List FileFact) : Nat :=
  match files with
  | [] => 0
  | f :: rest => f.bytes + rawBytes rest

theorem spend_sticky (b : Budget) (s : Stop) (c t : Bool) (h : b.stop = some s) :
    spend b c t = (false, b) := by
  simp [spend, h]

theorem spend_cancel_priority (b : Budget) (t : Bool) (h : b.stop = none) :
    spend b true t = (false, { b with stop := some .cancelled }) := by
  simp [spend, h]

theorem spend_zero_entries (b : Budget) (t : Bool) (hs : b.stop = none) (he : b.entries = 0) :
    spend b false t = (false, { b with stop := some .entries }) := by
  simp [spend, hs, he]

theorem spend_true_decrements (b b' : Budget) (c t : Bool) (h : spend b c t = (true, b')) :
    b'.entries + 1 = b.entries ∧ b'.stop = none := by
  unfold spend at h
  cases hs : b.stop with
  | some s => simp [hs] at h
  | none =>
    cases c with
    | true => simp [hs] at h
    | false =>
      by_cases hz : b.entries = 0
      · simp [hs, hz] at h
      · cases t with
        | true => simp [hs, hz] at h
        | false =>
          simp only [hs, Option.isSome_none, Bool.false_eq_true, ↓reduceIte,
            beq_iff_eq, hz, Prod.mk.injEq] at h
          rcases h with ⟨_, rfl⟩
          exact ⟨by dsimp only; omega, rfl⟩

private theorem spend_false_entries_le (b b' : Budget) (c t : Bool)
    (h : spend b c t = (false, b')) :
    b'.entries ≤ b.entries := by
  unfold spend at h
  cases hs : b.stop with
  | some s =>
    simp only [hs, Option.isSome_some, ↓reduceIte, Prod.mk.injEq] at h
    cases h.2
    exact Nat.le_refl _
  | none =>
    cases c with
    | true =>
      simp only [hs, Option.isSome_none, Bool.false_eq_true, ↓reduceIte, Prod.mk.injEq] at h
      cases h.2
      exact Nat.le_refl _
    | false =>
      by_cases hz : b.entries = 0
      · simp only [hs, Option.isSome_none, Bool.false_eq_true, ↓reduceIte,
          beq_iff_eq, hz, Prod.mk.injEq] at h
        cases h.2
        dsimp only
        omega
      · cases t with
        | true =>
          simp only [hs, Option.isSome_none, Bool.false_eq_true, ↓reduceIte,
            beq_iff_eq, hz, Prod.mk.injEq] at h
          cases h.2
          exact Nat.le_refl _
        | false =>
          simp [hs, hz] at h

theorem spend_trace_bounded (b : Budget) (steps : List (Bool × Bool)) :
    spendCount b steps ≤ b.entries := by
  induction steps generalizing b with
  | nil => simp [spendCount]
  | cons step rest ih =>
    rcases step with ⟨c, t⟩
    unfold spendCount
    cases hs : spend b c t with
    | mk ok b' =>
      cases ok with
      | false =>
        simp only [Bool.false_eq_true, ↓reduceIte, Nat.zero_add]
        exact Nat.le_trans (ih b') (spend_false_entries_le b b' c t hs)
      | true =>
        simp only [↓reduceIte]
        have hdec := (spend_true_decrements b b' c t hs).1
        have hrest := ih b'
        omega

theorem firstNameOf_hardlink_seen_false (b : Budget) (f : FileFact)
    (hf : f.isFile = true) (hl : 2 ≤ f.nlink) (hs : f.inode ∈ b.seen) :
    firstNameOf b f = (false, b) := by
  unfold firstNameOf
  have hnot : ¬ (f.nlink < 2) := by omega
  simp [hf, hnot, hs]

theorem firstNameOf_hardlink_second_false (b b' : Budget) (f : FileFact)
    (hf : f.isFile = true) (hl : 2 ≤ f.nlink) (h : firstNameOf b f = (true, b')) :
    firstNameOf b' f = (false, b') := by
  unfold firstNameOf at h
  have hnot : ¬ (f.nlink < 2) := by omega
  simp only [hf, Bool.not_true, hnot, decide_false, Bool.or_false,
    Bool.false_eq_true, ↓reduceIte] at h
  split at h
  · simp at h
  · simp only [Prod.mk.injEq] at h
    rcases h with ⟨_, rfl⟩
    exact firstNameOf_hardlink_seen_false _ f hf hl (by simp)

theorem accountFiles_le_raw (b : Budget) (files : List FileFact) :
    accountFiles b files ≤ rawBytes files := by
  induction files generalizing b with
  | nil => simp [accountFiles, rawBytes]
  | cons f rest ih =>
    unfold accountFiles rawBytes
    cases hf : firstNameOf b f with
    | mk ok b' =>
      have hrest := ih b'
      cases ok <;> simp <;> omega

end FunnyFileManager.ByteBudget
