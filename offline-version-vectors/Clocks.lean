abbrev Clock := Nat × Nat

def Included (a b : Clock) : Prop := a.1 ≤ b.1 ∧ a.2 ≤ b.2

def join (a b : Clock) : Clock :=
  (max a.1 b.1, max a.2 b.2)

theorem join_spec (a b z : Clock) :
    Included (join a b) z ↔
      Included a z ∧ Included b z := by
  simp only [Included, join, Nat.max_le]
  omega
