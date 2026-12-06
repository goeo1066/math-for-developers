def merge (saved report : Nat) : Nat := saved ||| report

theorem replay (saved report : Nat) :
    merge (merge saved report) report = merge saved report := by
  apply Nat.eq_of_testBit_eq
  intro i
  simp only [merge, Nat.testBit_or, Bool.or_assoc, Bool.or_self]

theorem order (a b : Nat) : merge a b = merge b a := by
  apply Nat.eq_of_testBit_eq
  intro i
  simp only [merge, Nat.testBit_or, Bool.or_comm]

theorem grouping (a b c : Nat) :
    merge (merge a b) c = merge a (merge b c) := by
  apply Nat.eq_of_testBit_eq
  intro i
  simp only [merge, Nat.testBit_or, Bool.or_assoc]

example : merge (merge 5 6) 6 = 7 := by decide
