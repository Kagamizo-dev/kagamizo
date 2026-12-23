/-
The open-weight video pipeline's planning rule (modules/media-pipeline):
a shot of `n` seconds planned on an engine that accepts at most `cap`
seconds per segment is split greedily into segments of `cap` seconds and
one final segment for the remainder. Every segment is positive, none is
longer than the cap, and the segments add up to the shot duration.

`Splits` is the relation the Rust `chunk_seconds` implements and the
planner's `plan_brief` mirrors. The theorems state the three guarantees
the plan's validation relies on: no segment exceeds the engine's declared
cap, every segment is non-empty, and the shot is covered exactly.
-/
namespace Kagamizo.MediaPipeline

/-- One segment length is at most the engine's cap. -/
inductive Splits (cap : Nat) : Nat → List Nat → Prop
  /-- A zero-second shot has no segments. -/
  | nil : Splits cap 0 []
  /-- The remainder fits in one segment. -/
  | single {n : Nat} (hpos : 0 < n) (hle : n ≤ cap) : Splits cap n [n]
  /-- A shot longer than the cap takes one full segment and the rest. -/
  | cons {n : Nat} {xs : List Nat} (hcap : 0 < cap) (hmore : cap < n)
      (h : Splits cap (n - cap) xs) : Splits cap n (cap :: xs)

/-- A valid split covers its shot exactly: the segments sum to the duration. -/
theorem Splits.sum {cap n : Nat} {xs : List Nat} (h : Splits cap n xs) :
    xs.sum = n := by
  induction h with
  | nil => simp
  | single hpos hle => simp
  | cons hcap hmore h ih =>
      simp [List.sum_cons, ih]
      omega

/-- No segment asks an engine for more seconds than its cap allows. -/
theorem Splits.mem_le {cap n x : Nat} {xs : List Nat}
    (h : Splits cap n xs) (hx : x ∈ xs) : x ≤ cap := by
  induction h with
  | nil => simp at hx
  | single hpos hle =>
      simp at hx
      subst hx
      exact hle
  | cons hcap hmore h ih =>
      simp [List.mem_cons] at hx
      cases hx with
      | inl hx =>
          subst hx
          exact Nat.le_refl _
      | inr hx => exact ih hx

/-- Every segment asks for a positive number of seconds, so no empty clip
    is ever submitted or billed. -/
theorem Splits.mem_pos {cap n x : Nat} {xs : List Nat}
    (h : Splits cap n xs) (hx : x ∈ xs) : 0 < x := by
  induction h with
  | nil => simp at hx
  | single hpos hle =>
      simp at hx
      subst hx
      exact hpos
  | cons hcap hmore h ih =>
      simp [List.mem_cons] at hx
      cases hx with
      | inl hx =>
          subst hx
          exact hcap
      | inr hx => exact ih hx

/-- Rejected: a split whose pieces run past the cap, leave a gap, or contain
    an empty segment. The Rust tests walk the same cases. -/
example : Splits 5 12 [5, 5, 2] := by
  apply Splits.cons (by decide) (by decide)
  apply Splits.cons (by decide) (by decide)
  apply Splits.single (by decide) (by decide)

example : ¬ Splits 5 12 [5, 7] := by
  intro h
  have hle := Splits.mem_le h (x := 7) (by simp)
  simp at hle

example : ¬ Splits 5 12 [5, 5, 0, 2] := by
  intro h
  have hpos := Splits.mem_pos h (x := 0) (by simp)
  simp at hpos

end Kagamizo.MediaPipeline
