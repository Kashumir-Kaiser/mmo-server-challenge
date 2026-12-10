import Lean

namespace MpfFanout

/-- For one directed pair. Distance flags come from the native rounded kernel.
    A missing subject on its due phase must still run this transition. -/
structure Lane where
  live : Bool
  sameId : Bool
  due : Bool
  near : Bool
  entry : Bool
  keep : Bool
  deriving DecidableEq

structure Effect where
  emit : Bool
  known : Bool
  info : Bool
  leave : Bool
  deriving DecidableEq

def transition (g : Lane) (old : Bool) : Effect :=
  let emit := g.live && !g.sameId &&
    (if g.due then g.keep && (g.entry || old) else g.near)
  let known := if g.due then emit else old || emit
  ⟨emit, known, emit && !old, old && !known⟩

def trace (old : Bool) : List Lane → List Effect
  | [] => []
  | lane :: rest =>
    let e := transition lane old
    e :: trace e.known rest

/-- Models PartialMasks::resolve followed by apply_geometry. A clean key
    certifies ordered subject rows and viewer bits. Near/due and self are
    directed. The caller supplies current identity/liveness. -/
def repair (dirty : Bool) (cached exact : Lane) : Lane :=
  if dirty then exact else cached

theorem repair_trace (dirty : Nat → Bool) (cached exact : Nat → Lane)
    (clean : ∀ t, dirty t = false → cached t = exact t)
    (ticks : List Nat) (old : Bool) :
    trace old (ticks.map (fun t => repair (dirty t) (cached t) (exact t))) =
    trace old (ticks.map exact) := by
  have h : (fun t => repair (dirty t) (cached t) (exact t)) = exact := by
    funext t
    cases hd : dirty t with
    | false => simpa [repair, hd] using clean t hd
    | true => simp [repair, hd]
  rw [h]

/-- Capture the actual pure operation behind the cache hit guard. -/
theorem mask_hit {α β : Type} (kernel : α → β) (saved now : α)
    (sameInputs : saved = now) : kernel saved = kernel now := by rw [sameInputs]

/-- A partial packet plan chooses an ordered list of resident or freshly
    encoded frame bodies. current includes framing, padding and tail placement. -/
def body (blocks : List Nat) (encode : Nat → List UInt8) : List UInt8 :=
  blocks.flatMap encode

theorem partial_body_bytes (blocks : List Nat) (resident : Nat → Bool)
    (cached current : Nat → List UInt8)
    (validated : ∀ i, resident i = true → cached i = current i) :
    body blocks (fun i => if resident i then cached i else current i) =
    body blocks current := by
  have h : (fun i => if resident i then cached i else current i) = current := by
    funext i
    cases hr : resident i with
    | false => simp [hr]
    | true => simpa [hr] using validated i hr
  rw [h]

theorem current_headers_and_tail {α : Type} (header events payload tail : List α)
    (optimized : List α) (h : optimized = payload) :
    header ++ events ++ optimized ++ tail = header ++ events ++ payload ++ tail := by rw [h]

/-- Successful sendmmsg returns a prefix length; retry its remaining suffix. -/
theorem retry_suffix {α : Type} (packets : List α) (sent : Nat) :
    packets.take sent ++ packets.drop sent = packets := by simp

/-- Disjoint ownership in weighted_fanout at each recursive split. -/
theorem split_ownership (slot split stop : Nat) (live : slot < stop) :
    (slot < split ∨ split ≤ slot ∧ slot < stop) ∧
    ¬ (slot < split ∧ split ≤ slot ∧ slot < stop) := by omega

theorem crowd_record_bytes (players : Nat) :
    (players * (players - 1)) * 13 = players * ((players - 1) * 13) := Nat.mul_assoc _ _ _

/-- A receiver delivers the expected reliable sequence once. In-order retry
    progress presumes the expected frame and a subsequent ACK eventually arrive. -/
def receive (expected sequence : Nat) : Nat × Bool :=
  if sequence = expected then (expected + 1, true) else (expected, false)

theorem duplicate_after_delivery (expected : Nat) :
    receive (receive expected expected).1 expected = (expected + 1, false) := by
  simp [receive]

def useStep (elapsed balance rng : Nat) (draw : Nat → Nat × Nat) : Nat × Nat × Nat :=
  if elapsed < 20 then (15, balance, rng)
  else (0, balance + (draw rng).1, (draw rng).2)

theorem early_use_quiet (elapsed balance rng : Nat) (draw : Nat → Nat × Nat)
    (early : elapsed < 20) : useStep elapsed balance rng draw = (15,balance,rng) := by
  simp [useStep, early]

theorem legal_use_once (elapsed balance rng : Nat) (draw : Nat → Nat × Nat)
    (ready : 20 ≤ elapsed) :
    useStep elapsed balance rng draw = (0,balance + (draw rng).1,(draw rng).2) := by
  simp [useStep, Nat.not_lt.mpr ready]

def layerReason (valid terrain unlocked : Bool) : Nat :=
  if !valid || !terrain then 16 else if unlocked then 0 else 17

theorem terrain_before_unlock (valid unlocked : Bool) :
    layerReason valid false unlocked = 16 := by cases valid <;> cases unlocked <;> rfl

theorem locked_layer : layerReason true true false = 17 := rfl

/-- A word is interpreted only on its valid lanes. The width bound removes
    padded tail bits before enumerating IDs (append_mask / apply_geometry). -/
def lanes (width : Nat) (bit : Nat → Bool) : List Nat :=
  (List.range width).filter bit

theorem lane_membership (width i : Nat) (bit : Nat → Bool) :
    i ∈ lanes width bit ↔ i < width ∧ bit i = true := by
  simp [lanes]

theorem each_lane_once (width : Nat) (bit : Nat → Bool) :
    (lanes width bit).Nodup := List.Pairwise.filter bit List.nodup_range

def admitted (outer entry known self : Bool) : Bool :=
  !self && outer && (known || entry)
def departed (old next : Bool) : Bool := old && !next

theorem departure_bit (old next : Bool) :
    departed old next = true ↔ old = true ∧ next = false := by
  cases old <;> cases next <;> decide

/-- Word-lane and scalar due-phase predicates agree including self. -/
theorem due_lane (outer entry known self : Bool) :
    (transition ⟨true,self,true,false,entry,outer⟩ known).emit =
    admitted outer entry known self := by
  cases outer <;> cases entry <;> cases known <;> cases self <;> rfl

theorem near_between_due (entry keep : Bool) :
    transition ⟨true,false,false,true,entry,keep⟩ false =
      ⟨true,true,true,false⟩ := rfl

theorem retention_band (near : Bool) (known : Bool) :
    (transition ⟨true,false,true,near,false,true⟩ known).emit = known := by
  cases known <;> rfl

/-- The only data-dependent choice for a guarded coordinate block.
    native distance comparisons, with inclusive thresholds. -/
def classify (lo hi r exact : Nat) : Bool :=
  if hi ≤ r then true else if r < lo then false else decide (exact ≤ r)

theorem certified_or_exact (lo hi r exact : Nat) (bounds : lo ≤ exact ∧ exact ≤ hi) :
    classify lo hi r exact = decide (exact ≤ r) := by
  by_cases inside : hi ≤ r
  · have h : exact ≤ r := by omega
    simp [classify,inside,h]
  · by_cases outside : r < lo
    · have h : ¬ exact ≤ r := by omega
      simp [classify,inside,outside,h]
    · simp [classify,inside,outside]

/-- Finite ordered runs of STATE rows flatten to precisely the scalar byte
    sequence when adjoining ranges are coalesced without gaps. -/
theorem coalesce_records {α : Type} (left right : List α) (encode : α → List UInt8) :
    (left ++ right).flatMap encode = left.flatMap encode ++ right.flatMap encode := by
  simp

def packetRoom (reliable tail : Nat) := 1400 - (21 + 9 + reliable + tail)

theorem with_headers_fits (reliable tail records : Nat)
    (prefix : 21 + 9 + reliable + tail ≤ 1400)
    (fits : records ≤ packetRoom reliable tail / 13) :
    21 + 9 + reliable + tail + 13 * records ≤ 1400 := by
  unfold packetRoom at fits
  omega

inductive Frame where
  | event (bytes : List UInt8)
  | state (bytes : List UInt8)
  | tickEnd (bytes : List UInt8)
  deriving DecidableEq

def snapshot (events states : List (List UInt8)) (tail : List UInt8) : List Frame :=
  events.map Frame.event ++ states.map Frame.state ++ [Frame.tickEnd tail]

theorem exactly_one_end (events states : List (List UInt8)) (tail : List UInt8) :
    (snapshot events states tail).filter (fun f => match f with
      | .tickEnd _ => true | _ => false) = [Frame.tickEnd tail] := by
  induction events with
  | cons _ _ ih => simpa [snapshot, List.cons_append] using ih
  | nil =>
    induction states with
    | nil => rfl
    | cons _ _ ih => simpa [snapshot, List.cons_append] using ih

/-- Slot reuse is safe only under this publication guard or equivalent
    ownership. IDs here represent distinct live sessions, independent of slot. -/
def publish (owner current last tick : Nat) := decide (owner = current ∧ last < tick)
theorem stale_session_blocked (owner current last tick : Nat) (changed : owner ≠ current) :
    publish owner current last tick = false := by simp [publish, changed]
theorem publication_advances (owner current last tick : Nat)
    (ok : publish owner current last tick = true) : last < tick := by
  have h : owner = current ∧ last < tick := by simpa [publish] using ok
  exact h.2

def pickStep {α : Type} (full xOnly yOnly stay : α) (valid : α → Bool) : α :=
  if valid full then full else if valid xOnly then xOnly else if valid yOnly then yOnly else stay

theorem slide_x_precedes_y {α : Type} (full xOnly yOnly stay : α) (valid : α → Bool)
    (blocked : valid full = false) (xok : valid xOnly = true) :
    pickStep full xOnly yOnly stay valid = xOnly := by simp [pickStep,blocked,xok]

theorem ack_at_rest {α : Type} (position : α) (seq : Nat) :
    ((position,seq) : α × Nat).1 = position ∧
    ((position,seq) : α × Nat).2 = seq := ⟨rfl,rfl⟩


end MpfFanout
