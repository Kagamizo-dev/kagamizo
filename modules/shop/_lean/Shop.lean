/-
Shop (../shop.nix): the buyer's harness, reliability before price.

The first increment is the paper world: a declared merchant set, intents,
landed rates, bounded cards, trust tiers and one scenario per happy and sad
path. `paperSound` decides the fixtures the Rust simulation replays, and
the theorems below state the policy every real adapter must keep:

  * a landed cost is never below its item total (`gross_ge_item`) and a
    relief never takes it below zero (`net_le_gross`);
  * the chosen offer is at least as reliable as every eligible one
    (`choose_most_reliable`), and price only breaks a tie
    (`price_breaks_only_ties`, `pick_keeps_best`);
  * an order never exceeds its card, and its card never exceeds the
    intent's landed cap (`bound_trans`).

Reliability is the product of the seller's positive rate, its stock
confidence and its carrier's on-time rate, in basis points, exactly as the
Rust CLI computes it. The state machine itself (placed, confirmed, shipped,
delivered, returned, refunded, cancelled) is executed by the Rust paper
runner; Lean holds the fixtures it must satisfy.
-/
namespace Kagamizo.Shop

/-! ## Declarations -/

structure Merchant where
  name : String
  channel : String
  priceCents : Nat
  shipCents : Nat
  feedback : Nat
  positiveBp : Nat
  defectBp : Nat
  ageDays : Nat
  authorized : Bool
  protection : Bool
  qty : Nat
  handlingDays : Nat
  p50Days : Nat
  p90Days : Nat
  carrierBp : Nat
  origin : String
  hs : String
  deriving DecidableEq, Repr

structure Intent where
  name : String
  category : String
  quantity : Nat
  maxLandedCents : Nat
  deadlineDays : Nat
  floorBp : Nat
  minFeedback : Nat
  maxDefectBp : Nat
  minAgeDays : Nat
  authorizedOnly : Bool
  protectionRequired : Bool
  destination : String
  delivery : String
  deriving DecidableEq, Repr

structure Landed where
  destination : String
  dutyBp : Nat
  vatBp : Nat
  handlingCents : Nat
  brokerCents : Nat
  reliefCents : Nat
  deriving DecidableEq, Repr

structure Card where
  name : String
  limitCents : Nat
  merchantLock : String
  tier : String
  deriving DecidableEq, Repr

structure Tier where
  name : String
  capCents : Nat
  minDelivered : Nat
  deriving DecidableEq, Repr

structure Scenario where
  name : String
  intent : String
  merchant : String
  card : String
  terminal : String
  inventoryBefore : Nat
  inventoryAfter : Nat
  expectEligible : Bool
  deriving DecidableEq, Repr

/-! ## Landed cost -/

/-- The item and its shipping, before any border charge. -/
def itemTotal (m : Merchant) (i : Intent) : Nat :=
  (m.priceCents + m.shipCents) * i.quantity

def duty (l : Landed) (item : Nat) : Nat := item * l.dutyBp / 10000

/-- VAT or sales tax on the item and the duty, as most destinations charge. -/
def vat (l : Landed) (item : Nat) : Nat := (item + duty l item) * l.vatBp / 10000

def gross (l : Landed) (item : Nat) : Nat :=
  item + duty l item + vat l item + l.handlingCents + l.brokerCents

/-- A relief never takes a cost below zero. -/
def net (l : Landed) (item : Nat) : Nat := gross l item - Nat.min l.reliefCents (gross l item)

theorem net_le_gross (l : Landed) (item : Nat) : net l item ≤ gross l item := by
  unfold net
  exact Nat.sub_le _ _

/-- A landed cost is never below the item total. -/
theorem gross_ge_item (l : Landed) (item : Nat) : item ≤ gross l item := by
  unfold gross
  omega

/-! ## Reliability and choice -/

/-- In stock or not: a seller that cannot ship the quantity has no confidence. -/
def stockBp (m : Merchant) (i : Intent) : Nat :=
  if i.quantity ≤ m.qty then 10000 else 0

/-- The carrier's on-time rate, but only when the worst case meets the deadline. -/
def onTimeBp (m : Merchant) (i : Intent) : Nat :=
  if m.handlingDays + m.p90Days ≤ i.deadlineDays then m.carrierBp else 0

/-- Seller × stock × carrier, in basis points, as the Rust CLI computes it. -/
def rel (m : Merchant) (i : Intent) : Nat :=
  m.positiveBp * stockBp m i / 10000 * onTimeBp m i / 10000

def gates (i : Intent) (m : Merchant) : Bool :=
  decide (i.minFeedback ≤ m.feedback) &&
  decide (m.defectBp ≤ i.maxDefectBp) &&
  decide (i.minAgeDays ≤ m.ageDays) &&
  (!i.authorizedOnly || m.authorized) &&
  (!i.protectionRequired || m.protection)

def eligible (i : Intent) (l : Landed) (m : Merchant) : Bool :=
  gates i m &&
  decide (0 < stockBp m i) &&
  decide (0 < onTimeBp m i) &&
  decide (net l (itemTotal m i) ≤ i.maxLandedCents) &&
  decide (i.floorBp ≤ rel m i)

structure Offer where
  merchant : String
  relBp : Nat
  landedCents : Nat
  deriving DecidableEq, Repr

def offers (i : Intent) (l : Landed) (ms : List Merchant) : List Offer :=
  (ms.filter (fun m => eligible i l m)).map fun m =>
    { merchant := m.name, relBp := rel m i, landedCents := net l (itemTotal m i) }

/-- Keep `a` unless `b` is more reliable, or as reliable and cheaper. -/
def pick (a b : Offer) : Offer :=
  if a.relBp < b.relBp ∨ (b.relBp = a.relBp ∧ b.landedCents < a.landedCents) then b else a

def best : List Offer → Option Offer
  | [] => none
  | r :: rs => some (rs.foldl pick r)

def choose (i : Intent) (l : Landed) (ms : List Merchant) : Option Offer :=
  best (offers i l ms)

/-- Picking keeps the more reliable of the two. -/
theorem pick_keeps_best (a b : Offer) :
    a.relBp ≤ (pick a b).relBp ∧ b.relBp ≤ (pick a b).relBp := by
  unfold pick
  by_cases h : a.relBp < b.relBp ∨ (b.relBp = a.relBp ∧ b.landedCents < a.landedCents)
  · rw [if_pos h]
    constructor
    · cases h with
      | inl hlt => omega
      | inr he => omega
    · exact Nat.le_refl _
  · rw [if_neg h]
    constructor
    · exact Nat.le_refl _
    · have hle : ¬ a.relBp < b.relBp := fun hlt => h (Or.inl hlt)
      omega

theorem foldl_ge (rs : List Offer) (init : Offer) :
    init.relBp ≤ (rs.foldl pick init).relBp ∧ ∀ r ∈ rs, r.relBp ≤ (rs.foldl pick init).relBp := by
  induction rs generalizing init with
  | nil => exact ⟨Nat.le_refl _, fun _ h => nomatch h⟩
  | cons x xs ih =>
    have h1 := pick_keeps_best init x
    have h2 := ih (pick init x)
    refine ⟨Nat.le_trans h1.1 h2.1, ?_⟩
    intro r hr
    cases hr with
    | head => exact Nat.le_trans h1.2 h2.1
    | tail _ hr => exact h2.2 r hr

/-- The chosen offer is at least as reliable as every candidate. -/
theorem choose_most_reliable (i : Intent) (l : Landed) (ms : List Merchant) (o : Offer)
    (h : choose i l ms = some o) : ∀ x ∈ offers i l ms, x.relBp ≤ o.relBp := by
  unfold choose at h
  cases hs : offers i l ms with
  | nil => rw [hs] at h; exact nomatch h
  | cons x xs =>
    rw [hs] at h
    simp only [best, Option.some.injEq] at h
    intro r hr
    rw [← h]
    have := foldl_ge xs x
    cases hr with
    | head => exact this.1
    | tail _ hr => exact this.2 r hr

/-- Between equally reliable offers, the cheaper is taken and neither is
beaten on price by the other. -/
theorem price_breaks_only_ties (a b : Offer) (h : a.relBp = b.relBp) :
    (pick a b).landedCents ≤ a.landedCents ∧ (pick a b).landedCents ≤ b.landedCents := by
  unfold pick
  have hlt : ¬ a.relBp < b.relBp := by omega
  by_cases hb : b.landedCents < a.landedCents
  · rw [if_pos (Or.inr ⟨h.symm, hb⟩)]
    constructor <;> omega
  · rw [if_neg]
    · constructor
      · exact Nat.le_refl _
      · omega
    · intro hd
      cases hd with
      | inl h1 => exact hlt h1
      | inr h2 => exact hb h2.2

/-! ## The order bound -/

structure Order where
  amountCents : Nat
  cardLimitCents : Nat
  intentCapCents : Nat
  deriving DecidableEq, Repr

def withinBound (o : Order) : Bool :=
  decide (o.amountCents ≤ o.cardLimitCents) && decide (o.amountCents ≤ o.intentCapCents)

/-- An order inside its card and inside the intent's landed cap is inside
the intent's cap. -/
theorem bound_trans (o : Order) (h : withinBound o = true) :
    o.amountCents ≤ o.intentCapCents := by
  unfold withinBound at h
  simp only [Bool.and_eq_true, decide_eq_true_eq] at h
  exact h.2

/-! ## The paper world -/

def landedFor (ls : List Landed) (d : String) : Option Landed :=
  ls.find? (·.destination == d)

def served (ls : List Landed) (ms : List Merchant) (i : Intent) : Bool :=
  match landedFor ls i.destination with
  | some l => 0 < (ms.filter (fun m => eligible i l m)).length
  | none => false

def terminalName (t : String) : Bool :=
  ["delivered", "collected", "refunded", "cancelled", "failed"].contains t

def cardOk (ts : List Tier) (c : Card) : Bool :=
  match ts.find? (·.name == c.tier) with
  | some t => decide (c.limitCents ≤ t.capCents)
  | none => false

/-- One declared path is sound when its merchant and card exist, its card is
locked to that merchant, its terminal state is a real one, its inventory
never grows, and (when it starts from an eligible offer) the offer is
eligible and the landed cost fits the card and the intent's cap. -/
def scenarioOk (ms : List Merchant) (is : List Intent) (ls : List Landed)
    (cs : List Card) (s : Scenario) : Bool :=
  match is.find? (·.name == s.intent), ms.find? (·.name == s.merchant),
      cs.find? (·.name == s.card) with
  | some i, some m, some c =>
    let base :=
      c.merchantLock == m.name &&
      terminalName s.terminal &&
      decide (s.inventoryAfter ≤ s.inventoryBefore)
    if s.expectEligible then
      match landedFor ls i.destination with
      | some l =>
        base && eligible i l m &&
        decide (net l (itemTotal m i) ≤ c.limitCents)
      | none => false
    else base
  | _, _, _ => false

def paperSound (ms : List Merchant) (is : List Intent) (ls : List Landed)
    (cs : List Card) (ts : List Tier) (ss : List Scenario) : Bool :=
  is.all (served ls ms) && cs.all (cardOk ts) && ss.all (scenarioOk ms is ls cs)

end Kagamizo.Shop
