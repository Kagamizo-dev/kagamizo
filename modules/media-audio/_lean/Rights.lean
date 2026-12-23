/-
The derived-rights rule for the audio tools (modules/media-audio): a work
derived from a pool entry may only use what its source permits, and the
source's permitted uses are narrowed, never widened. `derive` is the Rust
`derive_rights` in `../_src/src/lib.rs`, and the theorems state what it
guarantees: a derived use is a source use, a subset, and narrowing can never
introduce a commercial use the source forbade.

The source's own well-formedness rule (a NonCommercial license forbids a
commercial use) is stated and proved in `../../media-yt/_lean/Pool.lean`.
-/
namespace Kagamizo.MediaAudio

/-- What a source or a derivative may be used for. -/
inductive Use where
  | analysis
  | personalDerivative
  | commercial
  | redistribution
  deriving DecidableEq, Repr

/-- Narrow a source's permitted uses to the ones a derivative asks for. -/
def derive (source wanted : List Use) : List Use :=
  source.filter wanted.contains

/-- Every use of a derivative is a use of its source. -/
theorem mem_derive {source wanted : List Use} {u : Use} (h : u ∈ derive source wanted) :
    u ∈ source := by
  simp [derive] at h
  exact h.1

/-- The derived list is a subset of the source's. -/
theorem derived_subset (source wanted : List Use) :
    ∀ u, u ∈ derive source wanted → u ∈ source :=
  fun _ h => mem_derive h

/-- Narrowing never introduces a commercial use the source forbade. -/
theorem derived_no_commercial {source wanted : List Use} (h : Use.commercial ∉ source) :
    Use.commercial ∉ derive source wanted := by
  intro hc
  exact h (mem_derive hc)

/-- Narrowing never introduces a redistribution the source forbade. -/
theorem derived_no_redistribution {source wanted : List Use}
    (h : Use.redistribution ∉ source) : Use.redistribution ∉ derive source wanted := by
  intro hc
  exact h (mem_derive hc)

/-- A derivative of an all-rights-reserved recording gains nothing. -/
example : derive [.analysis, .personalDerivative] [.commercial] = [] := by decide

/-- Asking for commercial when the source has none leaves it out. -/
example : Use.commercial ∉ derive [.analysis] [.analysis, .commercial] := by decide

end Kagamizo.MediaAudio
