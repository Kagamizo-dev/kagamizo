/-
The open-weights-only coverage rule (modules/media-models): every task in
the media flow has a declared default model, that default is open weights,
and its output modality is one the flow knows. The catalog is declared in
Nix (`../default.nix`) and rendered here as `entries` and `expected`, so the
Lean facts and the Nix catalog are one declaration.

`openAll`, `modalityAll`, `covers` and `tasksUnique` are the predicates the
rendered facts decide; the theorems state what each guarantees. The facts
also decide the concrete `openAll entries = true` and so on, but those are
data, not the rule.
-/
namespace Kagamizo.MediaModels

/-- One task's default model, its openness and its output modality. -/
structure Entry where
  task : String
  defaultModel : String
  openWeights : Bool
  modality : String
  deriving DecidableEq, Repr

/-- The output modalities the flow knows. -/
def MODALITIES : List String := ["image", "video", "audio", "text"]

/-- Every entry is open weights. -/
def openAll (es : List Entry) : Bool := es.all (fun e => e.openWeights)

/-- Every entry's modality is known. -/
def modalityAll (es : List Entry) : Bool :=
  es.all (fun e => MODALITIES.contains e.modality)

/-- Every expected task has an entry. -/
def covers (expected : List String) (es : List Entry) : Bool :=
  expected.all (fun t => es.any (fun e => e.task == t))

/-- No task is declared twice. -/
def tasksUnique (es : List Entry) : Bool :=
  (es.map (·.task)).eraseDups.length == es.length

/-- A catalog that passes `openAll` declares no closed model. -/
theorem openAll_sound {es : List Entry} (h : openAll es = true) :
    ∀ e, e ∈ es → e.openWeights = true := by
  intro e he
  simp only [openAll, List.all_eq_true] at h
  exact h e he

/-- A catalog that passes `modalityAll` names only known modalities. -/
theorem modalityAll_sound {es : List Entry} (h : modalityAll es = true) :
    ∀ e, e ∈ es → MODALITIES.contains e.modality = true := by
  intro e he
  simp only [modalityAll, List.all_eq_true] at h
  exact h e he

/-- A catalog that passes `covers` has an entry for every expected task. -/
theorem covers_sound {expected : List String} {es : List Entry}
    (h : covers expected es = true) :
    ∀ t, t ∈ expected → ∃ e, e ∈ es ∧ e.task = t := by
  intro t ht
  simp only [covers, List.all_eq_true] at h
  have ht' := h t ht
  simp only [List.any_eq_true] at ht'
  rcases ht' with ⟨e, he, htask⟩
  exact ⟨e, he, by simpa using htask⟩

/-- A catalog that passes `tasksUnique` declares each task once. -/
theorem tasksUnique_sound {es : List Entry} (h : tasksUnique es = true) :
    (es.map (·.task)).eraseDups.length = es.length := by
  simp only [tasksUnique] at h
  simpa using h

end Kagamizo.MediaModels
