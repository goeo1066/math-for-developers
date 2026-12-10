-- Before rounding, these weights have the common denominator scale squared.
def weight (scale front back : Nat) : Nat :=
  front * scale + (scale - front) * back

theorem total_budget (s f b : Nat) (hf : f ≤ s) (hb : b ≤ s) :
    weight s f b + (s - f) * (s - b) = s * s := by
  have front_sum : f + (s - f) = s := by omega
  have back_sum : b + (s - b) = s := by omega
  calc
    weight s f b + (s - f) * (s - b) =
        f * s + (s - f) * (b + (s - b)) := by
          simp only [weight, Nat.mul_add, Nat.add_assoc]
    _ = (f + (s - f)) * s := by rw [back_sum, Nat.add_mul]
    _ = s * s := by rw [front_sum]

theorem opacity_swaps (s f b : Nat) (hf : f ≤ s) (hb : b ≤ s) :
    weight s f b = weight s b f := by
  have ab := total_budget s f b hf hb
  have ba := total_budget s b f hb hf
  rw [Nat.mul_comm (s - b) (s - f)] at ba
  omega

-- Straight grayscale byte from the weighted color sum, rounding half up.
def grayByte (s f b frontGray backGray : Nat) : Nat :=
  let w := weight s f b
  if w = 0 then 0 else
    (frontGray * f * s + backGray * (s - f) * b + w / 2) / w

example : weight 5 2 3 = 19 ∧ weight 5 3 2 = 19 := by decide
example : grayByte 5 2 3 255 0 = 134 := by decide
example : grayByte 5 3 2 0 255 = 54 := by decide
example : (weight 255 102 153 + 127) / 255 = 194 := by decide
example : grayByte 255 0 0 150 230 = 0 := by decide
