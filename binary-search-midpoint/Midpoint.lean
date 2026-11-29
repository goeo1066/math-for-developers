def midpoint (lo hi : Nat) : Nat := lo + (hi - lo) / 2

theorem midpoint_inside (lo hi : Nat) (h : lo < hi) :
    lo ≤ midpoint lo hi ∧ midpoint lo hi < hi := by
  unfold midpoint
  omega

theorem both_updates_shrink (lo hi : Nat) (h : lo < hi) :
    midpoint lo hi - lo < hi - lo ∧
    hi - (midpoint lo hi + 1) < hi - lo := by
  have bounds := midpoint_inside lo hi h
  omega
