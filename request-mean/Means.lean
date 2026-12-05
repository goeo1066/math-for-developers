def total : List Nat → Nat
  | [] => 0
  | x :: xs => x + total xs

theorem merge_totals (a b : List Nat) :
    total (a ++ b) = total a + total b ∧
    (a ++ b).length = a.length + b.length := by
  constructor
  · induction a with
    | nil => simp [total]
    | cons x xs ih => simp [total, ih, Nat.add_assoc]
  · simp

example : 100 * 10 + 111 = 11 * 101 := by decide

example : 10 + 100 * 111 = 110 * 101 := by decide
