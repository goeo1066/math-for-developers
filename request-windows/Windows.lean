def before (f : Nat → Nat) : Nat → Nat
  | 0 => 0
  | n + 1 => before f n + f n

def window (f : Nat → Nat) (lo : Nat) : Nat → Nat
  | 0 => 0
  | n + 1 => window f lo n + f (lo + n)

theorem split_prefix (f : Nat → Nat) (lo len : Nat) :
    before f (lo + len) = before f lo + window f lo len := by
  induction len with
  | zero => simp [window]
  | succ n ih => simp [Nat.add_succ, before, window, ih, Nat.add_assoc]

theorem window_difference (f : Nat → Nat) (lo len : Nat) :
    before f (lo + len) - before f lo = window f lo len := by
  have h := split_prefix f lo len
  omega

def requests (i : Nat) : Nat := [4, 0, 7, 3, 2].getD i 0

example : before requests 4 - before requests 1 = 10 := by decide
example : window requests 1 3 = 10 := by decide
