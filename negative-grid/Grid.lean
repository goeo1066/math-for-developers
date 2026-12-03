def chunk (x : Int) : Int := x / 16

def localCell (x : Int) : Int := x % 16

theorem address_spec (x : Int) :
    x = 16 * chunk x + localCell x ∧
    0 ≤ localCell x ∧ localCell x < 16 := by
  unfold chunk localCell
  omega

theorem unique_address (x c r : Int)
    (h : x = 16 * c + r)
    (lo : 0 ≤ r) (hi : r < 16) :
    c = chunk x ∧ r = localCell x := by
  unfold chunk localCell
  omega
