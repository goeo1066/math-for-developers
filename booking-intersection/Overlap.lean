def Inside (s e t : Nat) : Prop :=
  s ≤ t ∧ t < e

theorem overlap_iff (a b c d : Nat) :
    max a c < min b d ↔
    ∃ t, Inside a b t ∧ Inside c d t := by
  constructor
  · intro h
    refine ⟨max a c, ?_⟩
    unfold Inside
    omega
  · rintro ⟨t, ha, hc⟩
    unfold Inside at ha hc
    omega
