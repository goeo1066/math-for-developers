theorem split_spec (jobs workers : Nat) (hw : 0 < workers) :
    workers * (jobs / workers) + jobs % workers = jobs ∧
    jobs % workers < workers :=
  ⟨Nat.div_add_mod jobs workers, Nat.mod_lt jobs hw⟩

example : 4 * (10 / 4) + 10 % 4 = 10 := by decide
