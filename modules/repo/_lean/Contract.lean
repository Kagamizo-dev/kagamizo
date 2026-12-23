/-
The module contract (../contract.nix): every module is a self-contained
unit with a Nix entry, a shell library entry, a paper and a check named
after it. The two counts that are still above zero (library entries and
named checks) are a ratchet: the baseline may only fall.
-/
namespace Kagamizo.ModuleContract

structure Module where
  name : String
  hasNix : Bool
  hasLibrary : Bool
  hasPaper : Bool
  hasCheck : Bool
  deriving DecidableEq, Repr

/-- A module missing the thing the predicate picks. -/
def missing (ms : List Module) (p : Module → Bool) : Nat :=
  (ms.filter (fun m => !p m)).length

/-- The count never exceeds its declared baseline. -/
def withinBaseline (n baseline : Nat) : Bool :=
  decide (n ≤ baseline)

/-- Every module has its Nix entry; the counts of modules missing a shell
library entry, a named check and a paper are within their baselines (the
paper count is the same one checks.papers ratchets). -/
def contract (ms : List Module) (libraryBaseline checkBaseline paperBaseline : Nat) : Bool :=
  ms.all (fun m => m.hasNix) &&
  withinBaseline (missing ms (·.hasLibrary)) libraryBaseline &&
  withinBaseline (missing ms (·.hasCheck)) checkBaseline &&
  withinBaseline (missing ms (·.hasPaper)) paperBaseline

end Kagamizo.ModuleContract
