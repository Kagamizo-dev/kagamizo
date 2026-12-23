/-
The example module's rule (modules/example): the Lean model the Rust and
Nix sides implement. Rename the namespace, the rules and their theorem
names with the module; every `theorem` here must be listed in Paper.lean's
theorems and explained in its guarantees section.
-/
namespace Kagamizo.Example

/-- The declared maximum a message may have, in characters. -/
def maxLen : Nat := 100

/-- The rule: a message fits when it is no longer than maxLen. -/
def fits (s : String) : Bool := decide (s.length ≤ maxLen)

/-- A message that fits is no longer than the declared maximum. -/
theorem fits_length (s : String) (h : fits s = true) : s.length ≤ maxLen := by
  unfold fits at h
  exact of_decide_eq_true h

end Kagamizo.Example
