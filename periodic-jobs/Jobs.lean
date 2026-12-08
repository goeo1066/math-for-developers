-- Any common firing time forces both phases to agree modulo the gcd.
theorem same_phase_if_met (p q a b t : Nat)
    (ha : t % p = a % p) (hb : t % q = b % q) :
    a % p.gcd q = b % p.gcd q := by
  have hp := Nat.gcd_dvd_left p q
  have hq := Nat.gcd_dvd_right p q
  calc
    a % p.gcd q = (a % p) % p.gcd q := (Nat.mod_mod_of_dvd a hp).symm
    _ = (t % p) % p.gcd q := by rw [ha]
    _ = t % p.gcd q := Nat.mod_mod_of_dvd t hp
    _ = (t % q) % p.gcd q := (Nat.mod_mod_of_dvd t hq).symm
    _ = (b % q) % p.gcd q := by rw [hb]
    _ = b % p.gcd q := Nat.mod_mod_of_dvd b hq

-- For these two periods, agreement modulo two is also sufficient.
theorem six_ten_phases (a b : Nat) :
    (∃ t : Nat, t % 6 = a % 6 ∧ t % 10 = b % 10) ↔ a % 2 = b % 2 := by
  constructor
  · rintro ⟨t, ha, hb⟩
    omega
  · intro h
    refine ⟨25 * a + 6 * b, ?_⟩
    omega

theorem when_they_meet (t : Nat) :
    (t % 6 = 1 ∧ t % 10 = 3) ↔ t % 30 = 13 := by
  omega

theorem moved_one_minute (t : Nat) : ¬ (t % 6 = 1 ∧ t % 10 = 4) := by
  omega
