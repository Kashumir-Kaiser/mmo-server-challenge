import Lean

/-! Conditional arithmetic refinement for native binary32 certificates.
All finite f32 values are dyadic rationals and can be expressed as
integers in a common sufficiently fine unit. The following lemmas are
about those exact integers. They do NOT define the IEEE-754 evaluator
or prove the compiler implements it. Native checks discharge concrete
threshold/envelope cases; monotonic rounding remains an interface
assumption for arithmetic instructions. -/
namespace MpfNative

-- Distinct ordered inputs cannot round to reversed outputs if both
-- satisfy the nearest-value midpoint condition. Equal inputs require
-- a deterministic tie rule, as in RN-even.
theorem nearest_midpoint_order (a b ra rb : Int)
    (ordered : a < b)
    (nearA : rb < ra → ra + rb ≤ 2*a)
    (nearB : rb < ra → 2*b ≤ ra + rb) :
    ra ≤ rb := by
  by_cases h : rb < ra
  · have hA := nearA h
    have hB := nearB h
    omega
  · omega

-- The certificate gate is abs(direction) <= 9/8. Round multiply
-- and add with at most 1/8 of a world unit of absolute error each.
-- Then displacement is at most 47/8 < 6, including both errors.
theorem rounded_proposal_bound (u d product x proposal : Int)
    (unit : 0 < u)
    (dirLo : -9*u ≤ 8*d) (dirHi : 8*d ≤ 9*u)
    (mulLo : -u ≤ 8*(product-5*d))
    (mulHi : 8*(product-5*d) ≤ u)
    (addLo : -u ≤ 8*(proposal-x-product))
    (addHi : 8*(proposal-x-product) ≤ u) :
    x-6*u ≤ proposal ∧ proposal ≤ x+6*u := by omega

def clampAxis (v limit : Int) : Int :=
  if v < 0 then 0 else if limit < v then limit else v

theorem clamp_preserves_envelope (x v limit bound : Int)
    (world : 0 ≤ x ∧ x ≤ limit)
    (nonneg : 0 ≤ bound)
    (step : x-bound ≤ v ∧ v ≤ x+bound) :
    x-bound ≤ clampAxis v limit ∧ clampAxis v limit ≤ x+bound := by
  unfold clampAxis
  split
  · omega
  · split <;> omega

theorem slide_preserves_envelope (x v bound : Int) (take : Bool)
    (nonneg : 0 ≤ bound) (step : x-bound ≤ v ∧ v ≤ x+bound) :
    x-bound ≤ (if take then v else x) ∧
      (if take then v else x) ≤ x+bound := by
  cases take <;> simp <;> omega

-- Accumulate a uniform component envelope along an arbitrary motion
-- path, not only along a straight line.
def allowance (bound : Int) : Nat → Int
  | 0 => 0
  | n+1 => allowance bound n + bound

theorem accumulated_axis_bound (pos : Nat → Int) (bound : Int)
    (nonneg : 0 ≤ bound)
    (one : ∀ i, pos i-bound ≤ pos (i+1) ∧ pos (i+1) ≤ pos i+bound)
    (n : Nat) :
    pos 0-allowance bound n ≤ pos n ∧
      pos n ≤ pos 0+allowance bound n := by
  induction n with
  | zero => simp [allowance]
  | succ n ih =>
    have h := one n
    simp only [allowance]
    omega

-- Actual rounded-division cell thresholds are inside the padded
-- nominal interval, expressed in common dyadic units.
theorem threshold_encloses_cell (u nominal lo hi x : Int)
    (unit : 0 < u)
    (lower : nominal-u ≤ lo)
    (upper : hi ≤ nominal+25*u+u)
    (inside : lo ≤ x ∧ x ≤ hi) :
    nominal-u ≤ x ∧ x ≤ nominal+26*u := by omega

theorem padded_relative_axis (u s v sl vl : Int)
    (unit : 0 < u)
    (subject : sl-u ≤ s ∧ s ≤ sl+26*u)
    (viewer : vl-u ≤ v ∧ v ≤ vl+26*u) :
    sl-vl-27*u ≤ s-v ∧ s-v ≤ sl-vl+27*u := by omega

-- The native kernel uses separate sub, mul and add (no contraction).
-- Squaring on nonnegative rounded magnitudes and rounded addition are
-- monotone. With these interface hypotheses, interval classification
-- is exact for every enclosed lane, with no radius tolerance.
theorem rounded_rectangle (sq : Nat → Nat) (add : Nat → Nat → Nat)
    (sqMono : ∀ a b, a ≤ b → sq a ≤ sq b)
    (addMono : ∀ a b c d, a ≤ c → b ≤ d → add a b ≤ add c d)
    (xl x xh yl y yh : Nat)
    (hx : xl ≤ x ∧ x ≤ xh) (hy : yl ≤ y ∧ y ≤ yh) :
    add (sq xl) (sq yl) ≤ add (sq x) (sq y) ∧
      add (sq x) (sq y) ≤ add (sq xh) (sq yh) := by
  exact ⟨addMono _ _ _ _ (sqMono _ _ hx.1) (sqMono _ _ hy.1),
    addMono _ _ _ _ (sqMono _ _ hx.2) (sqMono _ _ hy.2)⟩

theorem table_integer_exact : 227*227+227*227 < (2:Nat)^24 := by decide
theorem beyond_table_excluded : 9*25-27 > (155:Nat) := by decide
theorem clearance_margin : 8*6 > (47:Nat) := by decide

theorem positive_direction_stays_in_cell (lo x next hi : Int)
    (inside : lo ≤ x) (ordered : x ≤ next) (bound : next < hi) :
    lo ≤ next ∧ next < hi := by omega

theorem negative_direction_stays_in_cell (lo x next hi : Int)
    (inside : x < hi) (ordered : next ≤ x) (bound : lo ≤ next) :
    lo ≤ next ∧ next < hi := by omega

end MpfNative
