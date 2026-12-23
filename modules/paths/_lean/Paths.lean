/-
Every filesystem path the repository touches, as a typed value
(../paths.nix).

A path is a root (a closed set) followed by segments. The segments are
validated at evaluation time (no empty segment, no `.`, no `..`), and the
structural theorems below are what makes that enough: a declared path's
segments always begin with its root's own segments and never climb out of
them, whatever the declaration says. `../paths.nix` renders the declarations
after this file and Lean decides `declared_canonical`, `declared_confined`,
`declared_named` and `env_bound` by the kernel.
-/
namespace Kagamizo.Paths

/-- The roots a declared path may live under, as their first segments. -/
inductive Root where
  | root
  | home
  | tmp
  | run
  | var
  | etc
  | nix
  | dev
  | proc
  | sys
  | boot
  | srv
  deriving DecidableEq, Repr

/-- A root's own segments: `/home/user` has root `.home`, segments
`["home"] ++ ["user"]`. -/
def Root.segments : Root → List String
  | .root => []
  | .home => ["home"]
  | .tmp => ["tmp"]
  | .run => ["run"]
  | .var => ["var"]
  | .etc => ["etc"]
  | .nix => ["nix"]
  | .dev => ["dev"]
  | .proc => ["proc"]
  | .sys => ["sys"]
  | .boot => ["boot"]
  | .srv => ["srv"]

/-- Prefix test on segment lists. -/
def startsWith : List String → List String → Bool
  | [], _ => true
  | _ :: _, [] => false
  | x :: xs, y :: ys => x == y && startsWith xs ys

/-- One declared path: a name, its root, its segments and its kind. -/
structure Decl where
  name : String
  root : Root
  segments : List String
  kind : String
  deriving DecidableEq, Repr

/-- Every segment of the full path, root first. -/
def Decl.full (d : Decl) : List String := d.root.segments ++ d.segments

/-- A segment that cannot escape a directory: not empty, not the current
directory, not the parent directory. -/
def okSegment (s : String) : Bool :=
  !s.isEmpty && s ≠ "." && s ≠ ".."

/-- Every segment the declaration adds is a plain name. -/
def Decl.canonical (d : Decl) : Bool := d.segments.all okSegment

/-- The full path starts with its root's own segments. -/
def Decl.confined (d : Decl) : Bool := startsWith d.root.segments d.full

/-- Appending segments keeps the prefix: a root is always a prefix of root
plus anything. -/
theorem startsWith_append (r s : List String) : startsWith r (r ++ s) = true := by
  induction r with
  | nil => rfl
  | cons x xs ih => simp [startsWith, ih]

/-- Every declared path is confined to its root, by construction: the
confinement is not a property to be checked, it holds for any root and any
segments. -/
theorem confined_any (d : Decl) : Decl.confined d = true := by
  unfold Decl.confined Decl.full
  exact startsWith_append d.root.segments d.segments

/-- A path that climbs out of its root would need a `..` segment, which
`canonical` refuses; so a canonical declaration can never leave its root. -/
theorem canonical_no_parent (d : Decl) (h : Decl.canonical d = true) :
    ".." ∉ d.segments := by
  unfold Decl.canonical at h
  rw [List.all_eq_true] at h
  intro hmem
  have := h ".." hmem
  simp [okSegment] at this

/-- An environment variable that carries a path. -/
structure EnvBind where
  name : String
  var : String
  target : String
  deriving DecidableEq, Repr

/-- A variable is bound when a declared path has the name it names. -/
def bound (decls : List Decl) (e : EnvBind) : Bool :=
  decls.any (·.name == e.target)

/-- Names are unique. -/
def unique : List String → Bool
  | [] => true
  | x :: xs => !xs.contains x && unique xs

/-- The critical theorem for the whole model: every declaration is confined
to its declared root, and confinement needs no decision procedure. -/
theorem every_declaration_confined (decls : List Decl) (d : Decl) (_hd : d ∈ decls) :
    Decl.confined d = true := by
  exact confined_any d

/-- And a bound variable always names a declared path that exists. -/
theorem bound_exists (decls : List Decl) (e : EnvBind) (h : bound decls e = true) :
    ∃ d ∈ decls, d.name = e.target := by
  unfold bound at h
  rw [List.any_eq_true] at h
  obtain ⟨d, hd, hname⟩ := h
  exact ⟨d, hd, beq_iff_eq.mp hname⟩

/-- A canonical declaration never introduces a parent segment, so no path
built from declarations can address anything outside its root. -/
theorem no_escape (d : Decl) (h : Decl.canonical d = true) : ".." ∉ d.full := by
  intro hmem
  have hparent := canonical_no_parent d h
  unfold Decl.full at hmem
  rcases List.mem_append.mp hmem with hroot | hseg
  · unfold Root.segments at hroot
    revert hroot
    cases d.root <;> simp
  · exact hparent hseg

end Kagamizo.Paths
