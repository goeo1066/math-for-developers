def euler (n : Nat) : Nat := n * n + n + 41

example : euler 40 = 41 * 41 := by decide

theorem factor_at_multiples (k : Nat) : 41 ∣ euler (41 * k) := by
  refine ⟨k * (41 * k) + k + 1, ?_⟩
  simp only [euler, Nat.mul_add, Nat.mul_one, Nat.mul_assoc]
