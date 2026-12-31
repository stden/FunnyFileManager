/-
  Formal specification and machine-checked proofs for banker's rounding
  (round-half-to-even) used by `FileSize` formatting
  (`src/values/entry/file_size.rs`).
-/

namespace FunnyFileManager.FileSizeRounding

def divideRounded (n d : Nat) : Nat :=
  let q := n / d
  let r := n % d
  let toNext := d - r
  let roundsUp := r > toNext || (r == toNext && q % 2 == 1)
  q + if roundsUp then 1 else 0

private theorem roundsUp_iff (n d : Nat) :
    (n % d > d - n % d || (n % d == d - n % d && (n / d) % 2 == 1)) = true ↔
    (2 * (n % d) > d ∨ (2 * (n % d) = d ∧ (n / d) % 2 = 1)) := by
  simp only [Bool.or_eq_true, Bool.and_eq_true, decide_eq_true_eq, beq_iff_eq]
  omega

theorem divideRounded_zero (d : Nat) (hd : 0 < d) : divideRounded 0 d = 0 := by
  unfold divideRounded
  simp only [Nat.zero_div, Nat.zero_mod, Nat.sub_zero]
  have h1 : ¬ (0 > d) := by omega
  simp [h1]

theorem divideRounded_bounds (n d : Nat) :
    n / d ≤ divideRounded n d ∧ divideRounded n d ≤ n / d + 1 := by
  unfold divideRounded
  dsimp only
  split <;> omega

theorem divideRounded_exact (n d : Nat) (hd : 0 < d) (hrem : n % d = 0) :
    divideRounded n d = n / d := by
  unfold divideRounded
  simp only [hrem, Nat.sub_zero]
  have h1 : ¬ (0 > d) := by omega
  have h2 : ¬ (0 = d) := by omega
  simp [h1, h2]

theorem divideRounded_tie_even (n d : Nat)
    (htie : 2 * (n % d) = d) (heven : (n / d) % 2 = 0) :
    divideRounded n d = n / d := by
  unfold divideRounded
  have hnot : ¬ (n % d > d - n % d) := by omega
  have hodd : ¬ ((n / d) % 2 = 1) := by omega
  simp [hnot, hodd]

theorem divideRounded_tie_odd (n d : Nat)
    (htie : 2 * (n % d) = d) (hodd : (n / d) % 2 = 1) :
    divideRounded n d = n / d + 1 := by
  unfold divideRounded
  dsimp only
  have hup : (decide (n % d > d - n % d) || (n % d == d - n % d && (n / d) % 2 == 1)) = true :=
    (roundsUp_iff n d).mpr (Or.inr ⟨htie, hodd⟩)
  rw [ite_eq_left hup]

theorem divideRounded_tie_result_even (n d : Nat) (htie : 2 * (n % d) = d) :
    divideRounded n d % 2 = 0 := by
  have hmod : (n / d) % 2 = 0 ∨ (n / d) % 2 = 1 := by omega
  rcases hmod with heven | hodd
  · rw [divideRounded_tie_even n d htie heven]
    exact heven
  · rw [divideRounded_tie_odd n d htie hodd]
    omega

theorem divideRounded_nearest (n d : Nat) (hd : 0 < d) :
    2 * n ≤ 2 * (divideRounded n d * d) + d ∧
    2 * (divideRounded n d * d) ≤ 2 * n + d := by
  have hdiv : d * (n / d) + n % d = n := Nat.div_add_mod n d
  have hmul_comm : (n / d) * d = d * (n / d) := Nat.mul_comm _ _
  have hrem_lt : n % d < d := Nat.mod_lt n hd
  unfold divideRounded
  dsimp only
  by_cases hup : (decide (n % d > d - n % d) || (n % d == d - n % d && (n / d) % 2 == 1)) = true
  · simp only [hup, ↓reduceIte, Nat.add_mul, Nat.one_mul, hmul_comm]
    have hrem_ge : 2 * (n % d) ≥ d := by
      have := (roundsUp_iff n d).mp hup
      omega
    omega
  · simp only [hup, Bool.false_eq_true, ↓reduceIte, Nat.add_zero, hmul_comm]
    have hle : 2 * (n % d) ≤ d := by
      cases Classical.em (2 * (n % d) ≤ d) with
      | inl h => exact h
      | inr hgt =>
        have hcond : 2 * (n % d) > d ∨ (2 * (n % d) = d ∧ (n / d) % 2 = 1) := Or.inl (by omega)
        exact absurd ((roundsUp_iff n d).mpr hcond) hup
    omega

theorem divideRounded_monotone (n₁ n₂ d : Nat) (_hd : 0 < d) (h : n₁ ≤ n₂) :
    divideRounded n₁ d ≤ divideRounded n₂ d := by
  have hq : n₁ / d ≤ n₂ / d := Nat.div_le_div_right h
  by_cases heq : n₁ / d = n₂ / d
  · have hdiv1 : d * (n₁ / d) + n₁ % d = n₁ := Nat.div_add_mod n₁ d
    have hdiv2 : d * (n₂ / d) + n₂ % d = n₂ := Nat.div_add_mod n₂ d
    rw [heq] at hdiv1
    have hrem : n₁ % d ≤ n₂ % d := by omega
    unfold divideRounded
    dsimp only
    rw [heq]
    split
    · rename_i h1
      rw [← heq] at h1
      have hc1 := (roundsUp_iff n₁ d).mp h1
      have h2 : (decide (n₂ % d > d - n₂ % d) || (n₂ % d == d - n₂ % d && (n₂ / d) % 2 == 1)) = true := by
        apply (roundsUp_iff n₂ d).mpr
        rw [heq] at hc1
        omega
      simp [h2]
    · omega
  · have hlt : n₁ / d + 1 ≤ n₂ / d := by omega
    have hb1 := (divideRounded_bounds n₁ d).2
    have hb2 := (divideRounded_bounds n₂ d).1
    omega

end FunnyFileManager.FileSizeRounding
