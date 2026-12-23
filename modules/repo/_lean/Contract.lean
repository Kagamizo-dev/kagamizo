/-
The module contract (../contract.nix): every module is a self-contained
unit with a typed identity in the module registry (module.entries), a Nix
entry, a shell library entry, a paper and a check named after it. The
counts that are still above zero (library entries and named checks) and
the paper count are ratchets: the baseline may only fall.
-/
namespace Kagamizo.ModuleContract

structure Module where
  name : String
  hasEntry : Bool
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

/-- Every module declares its registry entry and its Nix file; the counts
of modules missing a shell library entry, a named check and a paper are
within their baselines. -/
def contract (ms : List Module) (libraryBaseline checkBaseline paperBaseline : Nat) : Bool :=
  ms.all (fun m => m.hasNix && m.hasEntry) &&
  withinBaseline (missing ms (·.hasLibrary)) libraryBaseline &&
  withinBaseline (missing ms (·.hasCheck)) checkBaseline &&
  withinBaseline (missing ms (·.hasPaper)) paperBaseline

/-- No registry entry names a module directory that does not exist. -/
def noGhosts (ghosts : List String) : Bool :=
  ghosts.isEmpty

end Kagamizo.ModuleContract
