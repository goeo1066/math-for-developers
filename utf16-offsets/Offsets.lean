-- The four UTF-8 widths of Unicode scalar values.
inductive Width where
  | one | two | three | four
  deriving DecidableEq

def units : Width → Nat
  | .four => 2
  | _ => 1

def bytes : Width → Nat
  | .one => 1
  | .two => 2
  | .three => 3
  | .four => 4

def total (size : Width → Nat) : List Width → Nat
  | [] => 0
  | w :: ws => size w + total size ws

-- Reaching the end clamps any remaining units to that boundary.
def byteAt : List Width → Nat → Option Nat
  | [], _ => some 0
  | w :: ws, k =>
    if k = 0 then some 0
    else if k < units w then none
    else (byteAt ws (k - units w)).map (bytes w + ·)

theorem after_one (w : Width) (ws : List Width) (k : Nat) :
    byteAt (w :: ws) (units w + k) =
      (byteAt ws k).map (bytes w + ·) := by
  have hu : 0 < units w := by cases w <;> decide
  have hn : units w + k ≠ 0 := by omega
  have hlt : ¬ units w + k < units w := by omega
  have he : units w + k - units w = k := by omega
  simp [byteAt, hn, hlt, he]

theorem after_prefix (p s : List Width) (k : Nat) :
    byteAt (p ++ s) (total units p + k) =
      (byteAt s k).map (total bytes p + ·) := by
  induction p with
  | nil => simp [total]
  | cons w ws ih =>
    simp only [List.cons_append, total, Nat.add_assoc, after_one, ih]
    cases byteAt s k <;> simp [Nat.add_assoc]

theorem boundary (p s : List Width) :
    byteAt (p ++ s) (total units p) = some (total bytes p) := by
  have h := after_prefix p s 0
  have start : byteAt s 0 = some 0 := by cases s <;> simp [byteAt]
  simpa [start] using h

theorem split_pair (p s : List Width) :
    byteAt (p ++ .four :: s) (total units p + 1) = none := by
  rw [after_prefix]
  simp [byteAt, units]

theorem past_end (p : List Width) (extra : Nat) :
    byteAt p (total units p + extra) = some (total bytes p) := by
  simpa [byteAt] using after_prefix p [] extra

def filename : List Width := [.two, .four, .one, .one, .one]
example : byteAt filename 1 = some 2 ∧ byteAt filename 3 = some 6 := by decide
example : byteAt filename 2 = none := by decide
