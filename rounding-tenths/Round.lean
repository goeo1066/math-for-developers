def wholeUnits (n : Nat) : Nat :=
  let q := n / 10
  if n % 10 < 5 then q
  else if n % 10 = 5 then q + q % 2
  else q + 1

theorem nearest_error (n : Nat) :
    10 * wholeUnits n ≤ n + 5 ∧
    n ≤ 10 * wholeUnits n + 5 := by
  by_cases h₁ : n % 10 < 5 <;>
    by_cases h₂ : n % 10 = 5 <;>
    simp [wholeUnits, h₁, h₂] <;> omega

theorem even_at_ties (q : Nat) :
    wholeUnits (10 * q + 5) % 2 = 0 := by
  have hr : (10 * q + 5) % 10 = 5 := by omega
  have hq : (10 * q + 5) / 10 = q := by omega
  simp [wholeUnits, hr, hq]
  omega
