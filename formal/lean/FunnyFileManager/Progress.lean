/-
  Formal specification and machine-checked proofs for progress percentage
  and transfer rate helpers (`src/progress.rs`).
-/

namespace FunnyFileManager.Progress

def permilleOf (done total : Nat) : Nat :=
  if total = 0 then 0 else min ((done * 1000) / total) 1000

def snapshotPermille (doneFiles doneBytes totalFiles totalBytes : Nat) : Nat :=
  if totalBytes > 0 then permilleOf doneBytes totalBytes
  else permilleOf doneFiles totalFiles

def bytesPerSecond (doneBytes elapsedMs : Nat) : Nat :=
  if elapsedMs = 0 then 0 else (doneBytes * 1000) / elapsedMs

theorem permilleOf_zero_total (done : Nat) :
    permilleOf done 0 = 0 := by
  unfold permilleOf
  simp

theorem permilleOf_le_1000 (done total : Nat) :
    permilleOf done total ≤ 1000 := by
  unfold permilleOf
  split <;> omega

theorem permilleOf_complete (done total : Nat)
    (hpos : 0 < total) (hdone : total ≤ done) :
    permilleOf done total = 1000 := by
  unfold permilleOf
  have hne : total ≠ 0 := by omega
  simp only [hne, ↓reduceIte]
  have hmul : total * 1000 ≤ done * 1000 := Nat.mul_le_mul_right 1000 hdone
  have hdiv : 1000 ≤ (done * 1000) / total := by
    have h1 : (total * 1000) / total = 1000 := by
      rw [Nat.mul_comm total 1000]
      exact Nat.mul_div_cancel 1000 hpos
    calc
      1000 = (total * 1000) / total := h1.symm
      _ ≤ (done * 1000) / total := Nat.div_le_div_right hmul
  omega

theorem permilleOf_monotone_done (d₁ d₂ total : Nat) (h : d₁ ≤ d₂) :
    permilleOf d₁ total ≤ permilleOf d₂ total := by
  unfold permilleOf
  split
  · omega
  · have hdiv : (d₁ * 1000) / total ≤ (d₂ * 1000) / total :=
      Nat.div_le_div_right (Nat.mul_le_mul_right 1000 h)
    omega

theorem snapshotPermille_le_1000 (df db tf tb : Nat) :
    snapshotPermille df db tf tb ≤ 1000 := by
  unfold snapshotPermille
  split
  · exact permilleOf_le_1000 db tb
  · exact permilleOf_le_1000 df tf

theorem snapshotPermille_prefers_bytes (df db tf tb : Nat) (h : 0 < tb) :
    snapshotPermille df db tf tb = permilleOf db tb := by
  unfold snapshotPermille
  simp [h]

theorem snapshotPermille_falls_back_to_files (df db tf : Nat) :
    snapshotPermille df db tf 0 = permilleOf df tf := by
  unfold snapshotPermille
  simp

theorem bytesPerSecond_zero_elapsed (doneBytes : Nat) :
    bytesPerSecond doneBytes 0 = 0 := by
  unfold bytesPerSecond
  simp

theorem bytesPerSecond_monotone_bytes (b₁ b₂ ms : Nat) (h : b₁ ≤ b₂) :
    bytesPerSecond b₁ ms ≤ bytesPerSecond b₂ ms := by
  unfold bytesPerSecond
  split
  · omega
  · exact Nat.div_le_div_right (Nat.mul_le_mul_right 1000 h)

end FunnyFileManager.Progress
