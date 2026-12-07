def extent (n k : Nat) : Nat := max 1 (n / 2 ^ k)

theorem side_is_one (n k : Nat) (hn : n ≠ 0) :
    extent n k = 1 ↔ n.log2 ≤ k := by
  unfold extent
  have hp : 0 < 2 ^ k := Nat.pow_pos (by decide)
  have hb := Nat.log2_lt (n := n) (k := k + 1) hn
  rw [Nat.pow_succ, Nat.mul_comm (2 ^ k) 2] at hb
  have hd := @Nat.div_lt_iff_lt_mul (2 ^ k) n 2 hp
  omega

theorem both_are_one (w h k : Nat) (hw : w ≠ 0) (hh : h ≠ 0) :
    (extent w k = 1 ∧ extent h k = 1) ↔ (max w h).log2 ≤ k := by
  rw [side_is_one w k hw, side_is_one h k hh]
  have hm : max w h ≠ 0 := by omega
  have a := Nat.log2_lt (n := w) (k := k + 1) hw
  have b := Nat.log2_lt (n := h) (k := k + 1) hh
  have c := Nat.log2_lt (n := max w h) (k := k + 1) hm
  omega

example :
    ([0, 1, 2, 3].map fun k => (extent 13 k, extent 5 k)) =
      [(13, 5), (6, 2), (3, 1), (1, 1)] := by decide
