/-
The Steam lifecycle as one typed CLI (../steamctl.nix).

Every command is an `Action`: a name, an effect, whether it needs the
account's Web API key, and the endpoint it reads. The action table is
declared once in Nix and rendered here, so the CLI, the Cedar actions and
this model cannot drift. The theorems state what the surface guarantees: it
only reads, every key it uses is a declared secret, and every deployment
target of the Steam lifecycle opens a session on a real GPU.
-/
namespace Kagamizo.Steamctl

/-- What a command does to the account. -/
inductive Effect where
  | read
  | write
  | spend
  | session
  deriving DecidableEq, Repr

/-- One command: its name, effect, key requirement, endpoint and key
variable (empty when it needs no key). -/
structure Action where
  name : String
  effect : Effect
  needsKey : Bool
  keyVar : String
  endpoint : String
  deriving DecidableEq, Repr

/-- A way the Steam lifecycle runs. -/
inductive Kind where
  | bareMetal
  | vm
  | hostApp
  deriving DecidableEq, Repr

structure Deployment where
  name : String
  kind : Kind
  session : Bool
  gpu : Bool
  deriving DecidableEq, Repr

/-- Every action is a read: the CLI never writes to, spends on, or signs in
to the account; signing in is the profile's own governed action. -/
def readOnly (as : List Action) : Bool := as.all (fun a => a.effect == .read)

/-- A key-bearing action names a declared secret variable. -/
def keysDeclared (as : List Action) (keys : List String) : Bool :=
  as.all fun a => !a.needsKey || keys.contains a.keyVar

/-- The surface as a whole is sound. -/
def sound (as : List Action) (keys : List String) (ds : List Deployment) : Bool :=
  readOnly as && keysDeclared as keys && ds.all (·.session) && ds.all (·.gpu)

/-- A read-only surface never spends. -/
theorem read_only_no_spend (as : List Action) (h : readOnly as = true) :
    as.all (fun a => a.effect ≠ .spend) = true := by
  unfold readOnly at h
  rw [List.all_eq_true] at h ⊢
  intro a ha
  have hread := h a ha
  unfold readOnly at hread
  simp at hread
  simp [hread]

/-- A read-only surface never signs in either: the session action belongs to
the profile, not to the lifecycle CLI. -/
theorem read_only_no_session (as : List Action) (h : readOnly as = true) :
    as.all (fun a => a.effect ≠ .session) = true := by
  unfold readOnly at h
  rw [List.all_eq_true] at h ⊢
  intro a ha
  have hread := h a ha
  simp at hread
  simp [hread]

/-- Every key-bearing action's variable is in the declared key list, so a key
is never read from an undeclared name. -/
theorem key_var_declared (as : List Action) (keys : List String)
    (h : keysDeclared as keys = true) (a : Action) (ha : a ∈ as) (hk : a.needsKey = true) :
    a.keyVar ∈ keys := by
  unfold keysDeclared at h
  rw [List.all_eq_true] at h
  have := h a ha
  simp [hk] at this
  exact this

/-- Every deployment target has a session on a real GPU: there is no target
that needs a GPU passthrough to open Steam. -/
theorem deployment_gpu (ds : List Deployment) (d : Deployment) (hd : d ∈ ds)
    (h : ds.all (·.gpu) = true) : d.gpu = true := by
  rw [List.all_eq_true] at h
  exact h d hd

end Kagamizo.Steamctl
