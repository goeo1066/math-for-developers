-- The boundary is the floor of the ideal elapsed sample count k*p/q.
def edge (p q k : Nat) : Nat := k * p / q

theorem full_period (p q k : Nat) (hq : 0 < q) :
    edge p q (k + q) = edge p q k + p := by
  simp only [edge, Nat.add_mul]
  exact Nat.add_mul_div_left _ _ hq

-- In scaled units, actual is at or below ideal, by strictly less than q.
theorem bounded_error (p q k : Nat) (hq : 0 < q) :
    q * edge p q k ≤ k * p ∧ k * p < q * edge p q k + q := by
  have h := Nat.div_add_mod (k * p) q
  have r := Nat.mod_lt (k * p) hq
  unfold edge
  omega

def frame (k : Nat) : Nat := edge 8008 5 (k+1) - edge 8008 5 k
def carry (k : Nat) : Nat := (3 * k) % 5

-- The small state gives exactly the difference of successive full boundaries.
theorem use_carry (k : Nat) :
    frame k = if carry k + 3 ≥ 5 then 1602 else 1601 := by
  have decompose (n : Nat) : n * 8008 / 5 = 3 * n / 5 + 1601 * n := by
    have h : n * 8008 = 3 * n + 5 * (1601 * n) := by omega
    rw [h, Nat.add_mul_div_left _ _ (by decide : 0 < 5)]
  simp only [frame, edge, carry]
  rw [decompose, decompose]
  split <;> omega

theorem next_carry (k : Nat) :
    carry (k+1) = (carry k + 3) % 5 := by
  simp only [carry]
  omega

example : [frame 0, frame 1, frame 2, frame 3, frame 4] =
    [1601, 1602, 1601, 1602, 1602] := by decide
example : edge 8008 5 30000 = 48048000 := by decide
