/-
The media pool's rights rule (modules/media-yt): a source's license and the
uses it permits must agree, and a NonCommercial license can never permit a
commercial use. This is the rule the Rust `Rights::validate` implements
(`../_src/src/lib.rs`), which `ingest` runs before it writes an entry into
`media-pool.json`, so no manifest this module produces can grant a use its
source forbids.

`Rights.wellFormed` is the conjunction of three facts: a noncommercial
license forbids commercial use; the `commercialAllowed` flag is exactly
whether `commercial` is a permitted use; and `redistributionAllowed` is
exactly whether `redistribution` is. The theorems below read each fact back
out, which is what a later tool checks before it renders or exports.

The monotonicity rule for a derived work (its uses are a subset of its
source's) is stated where the derivative is made, in the audio tools'
Lean (`modules/media-audio/_lean/Rights.lean`).
-/
namespace Kagamizo.MediaYt

/-- A source's license, as published. A closed set: an unknown value is a
    distinct constructor, not a silent default. -/
inductive License where
  | allRightsReserved
  | publicDomain
  | cc0
  | ccBy
  | ccBySa
  | ccByNc
  | ccByNcSa
  | unknown
  deriving DecidableEq, Repr

/-- The licenses that forbid commercial use by construction. -/
def License.noncommercial : License → Bool
  | .ccByNc => true
  | .ccByNcSa => true
  | _ => false

/-- What a source may be used for. -/
inductive Use where
  | analysis
  | personalDerivative
  | commercial
  | redistribution
  deriving DecidableEq, Repr

/-- A rights record: the license, the permitted uses, and the two summary
    flags a reader can check at a glance. -/
structure Rights where
  license : License
  allowedUses : List Use
  commercialAllowed : Bool
  redistributionAllowed : Bool
  deriving DecidableEq, Repr

/-- A rights record is well formed when a NonCommercial license carries no
    commercial use, and each summary flag is exactly whether the matching use
    is permitted. Stated as a Prop so the theorems read as its projections. -/
def Rights.wellFormed (r : Rights) : Prop :=
  (r.license.noncommercial = true → r.commercialAllowed = false) ∧
  (r.commercialAllowed = true ↔ r.allowedUses.contains .commercial = true) ∧
  (r.redistributionAllowed = true ↔ r.allowedUses.contains .redistribution = true)

instance (r : Rights) : Decidable (Rights.wellFormed r) := by
  unfold Rights.wellFormed
  infer_instance

/-- A NonCommercial license never permits a commercial use. -/
theorem noncommercial_forbids_commercial (r : Rights) (h : r.wellFormed)
    (hnc : r.license.noncommercial = true) : r.commercialAllowed = false :=
  h.1 hnc

/-- A permitted commercial use sets `commercialAllowed`. -/
theorem commercial_use_implies_flag (r : Rights) (h : r.wellFormed)
    (hu : r.allowedUses.contains .commercial = true) : r.commercialAllowed = true :=
  h.2.1.mpr hu

/-- A permitted redistribution sets `redistributionAllowed`. -/
theorem redistribution_use_implies_flag (r : Rights) (h : r.wellFormed)
    (hu : r.allowedUses.contains .redistribution = true) : r.redistributionAllowed = true :=
  h.2.2.mpr hu

/-- A commercial flag without the matching use is refused. -/
example :
    ¬ Rights.wellFormed
        { license := .allRightsReserved, allowedUses := [.analysis],
          commercialAllowed := true, redistributionAllowed := false } := by
  decide

/-- A NonCommercial license with a commercial use is refused. -/
example :
    ¬ Rights.wellFormed
        { license := .ccByNc, allowedUses := [.commercial],
          commercialAllowed := true, redistributionAllowed := false } := by
  decide

/-- An all-rights-reserved recording kept private is well formed. -/
example :
    Rights.wellFormed
        { license := .allRightsReserved,
          allowedUses := [.analysis, .personalDerivative],
          commercialAllowed := false, redistributionAllowed := false } := by
  decide

end Kagamizo.MediaYt
