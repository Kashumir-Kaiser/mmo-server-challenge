import Lean

/-! Integer certificates for spatial exclusion and quiescent simulation.
Native f32 bounds, catalog parity, and source generation are separate
implementation obligations. No theorem assumes that a blocked player is
stationary for gameplay: the original movement command is retained. -/
namespace MpfSleep

def gridSide : Nat := 400
def layers : Nat := 4
def cellSize : Nat := 25
def maxAxisStep : Nat := 6

theorem mask_bytes : gridSide * gridSide * layers * 2 = 1280000 := by decide

-- A point inside both an interaction's bounding interval and a cell
-- forces those closed intervals to overlap. Apply on both axes.
theorem closed_overlap (lo hi p center radius : Int)
    (inCell : lo ≤ p ∧ p ≤ hi)
    (inRange : center - radius ≤ p ∧ p ≤ center + radius) :
    lo ≤ center + radius ∧ center - radius ≤ hi := by omega

-- Cells may touch; use their closest boundaries, not their centers.
theorem cell_gap (a b x y : Nat)
    (hx : x ≤ (a + 1) * 25) (hy : b * 25 ≤ y) :
    (b - a - 1) * 25 ≤ y - x := by omega

-- Each adjacent pair of labels differs by at most one. With zero
-- at every capability cell, any path to a source is at least the label.
theorem label_path (label : Nat → Nat) (n : Nat)
    (adj : ∀ i, label i ≤ label (i+1) + 1) :
    label 0 ≤ label n + n := by
  induction n with
  | zero => simp
  | succ n ih =>
    have h := adj n
    omega

theorem source_distance_bound (label : Nat → Nat) (n : Nat)
    (adj : ∀ i, label i ≤ label (i+1) + 1)
    (source : label n = 0) : label 0 ≤ n := by
  have h := label_path label n adj
  omega

-- A conservative per-axis movement envelope suffices. Using the
-- floor wake tick (rather than rounding up) can only wake early.
theorem before_wake_impossible (gap elapsed travelled : Nat)
    (h : elapsed < gap / 6)
    (movementBound : travelled ≤ elapsed * 6) :
    travelled < gap := by omega

-- Combine the spatial and temporal certificates for one separated axis.
theorem sleeping_cell_unreachable (a b x y elapsed : Nat)
    (hx : x ≤ (a+1)*25) (hy : b*25 ≤ y)
    (movementBound : y-x ≤ elapsed*6)
    (sleeping : elapsed < ((b-a-1)*25)/6) : False := by
  have hgap := cell_gap a b x y hx hy
  have hshort := before_wake_impossible ((b-a-1)*25) elapsed (y-x) sleeping movementBound
  omega

theorem capped_distance_safe (actual cap : Nat) : min actual cap ≤ actual :=
  Nat.min_le_left _ _

-- Repeated application of a deterministic fixed-state step is redundant.
-- A change of direction, position, terrain, layer or speed invalidates
-- this premise; the runtime must wake before applying such a change.
def repeatStep {α : Type} (step : α → α) (x : α) : Nat → α
  | 0 => x
  | n+1 => step (repeatStep step x n)

theorem fixed_point_sleep {α : Type} (step : α → α) (x : α)
    (fixed : step x = x) (ticks : Nat) : repeatStep step x ticks = x := by
  induction ticks with
  | zero => rfl
  | succ n ih => simp [repeatStep, ih, fixed]

-- A tick-driven subsystem whose no-event transition is identity can be
-- omitted for an entire quiet interval without changing its state.
theorem quiet_subsystem {α : Type} (step : α → α)
    (noEvent : ∀ x, step x = x) (x : α) (ticks : Nat) :
    repeatStep step x ticks = x :=
  fixed_point_sleep step x (noEvent x) ticks

end MpfSleep
