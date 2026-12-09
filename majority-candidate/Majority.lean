-- A state stores a tag and the number of unmatched copies of that tag.
abbrev State := Nat × Nat

def step (s : State) (x : Nat) : State :=
  if s.2 = 0 then (x, 1)
  else if s.1 = x then (s.1, s.2 + 1)
  else (s.1, s.2 - 1)

def weight (target x : Nat) : Int := if x = target then 1 else -1

def score (t : Nat) : List Nat → Int
  | [] => 0
  | x :: xs => weight t x + score t xs

def hits (t : Nat) : List Nat → Nat
  | [] => 0
  | x :: xs => (if x = t then 1 else 0) + hits t xs

def pending (t : Nat) (s : State) : Int :=
  if s.1 = t then (s.2 : Int) else -(s.2 : Int)

theorem step_bound (t x : Nat) (s : State) :
    pending t s + weight t x ≤ pending t (step s x) := by
  rcases s with ⟨c, b⟩
  cases b with
  | zero =>
    by_cases hc : c = t <;> by_cases hx : x = t <;>
      simp [pending, step, weight, hc, hx]
  | succ b =>
    by_cases h : c = x
    · subst x
      by_cases hc : c = t <;> simp [step, pending, weight, hc] <;> omega
    · by_cases hc : c = t <;> by_cases hx : x = t <;>
        simp_all [step, pending, weight] <;> omega

theorem scan_bound (t : Nat) (xs : List Nat) (s : State) :
    pending t s + score t xs ≤ pending t (xs.foldl step s) := by
  induction xs generalizing s with
  | nil => simp [score]
  | cons x xs ih =>
    have h₁ := step_bound t x s
    have h₂ := ih (step s x)
    simp only [score, List.foldl_cons]
    omega

theorem score_counts (t : Nat) (xs : List Nat) :
    score t xs = 2 * (hits t xs : Int) - (xs.length : Int) := by
  induction xs with
  | nil => rfl
  | cons x xs ih =>
    by_cases h : x = t <;> simp [score, weight, hits, h, ih] <;> omega

-- Every strict majority survives. Counts and list lengths are unbounded.
theorem majority_survives (t : Nat) (xs : List Nat)
    (h : xs.length < 2 * hits t xs) :
    (xs.foldl step (0, 0)).1 = t ∧ 0 < (xs.foldl step (0, 0)).2 := by
  have bound := scan_bound t xs (0, 0)
  have start : pending t (0, 0) = 0 := by simp [pending]
  rw [start, score_counts] at bound
  by_cases hc : (xs.foldl step (0, 0)).1 = t
  · simp [pending, hc] at bound
    exact ⟨hc, by omega⟩
  · simp [pending, hc] at bound
    omega

-- Tags 0, 1 and 2 stand for disk, dns and quota.
example : [0, 1, 0, 2, 0, 1, 0].foldl step (0, 0) = (0, 1) := by decide
example : [0, 1, 2, 1, 0, 2, 0].foldl step (0, 0) = (0, 1) := by decide
example : hits 0 [0, 1, 0, 2, 0, 1, 0] = 4 := by decide
example : hits 0 [0, 1, 2, 1, 0, 2, 0] = 3 := by decide
