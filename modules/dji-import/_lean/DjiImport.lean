/-
The DJI import's file rule (modules/dji-import): which files on the card
are included (the declared extensions less the excluded ones), and what
the manifest holds of them. The Rust `selected` and `manifest_of` implement
`selected` and `manifest` here; the theorems state what the rule
guarantees: a selected file's extension is in the included list, an
excluded extension is never selected, every manifest entry names a
selected file, and every pinned entry is 64 hex characters.
-/
namespace Kagamizo.DjiImport

/-- An extension as the rule compares it: lower case. -/
def normExt (s : String) : String := s.toLower

/-- A file's extension is included and not excluded. -/
def selected (included excluded : List String) (ext : String) : Bool :=
  included.contains (normExt ext) && !excluded.contains (normExt ext)

/-- One manifest entry: the file's path (under the card's root), its bytes
and its SHA-256. -/
structure Entry where
  path : String
  bytes : Nat
  sha256 : String
  deriving DecidableEq, Repr

def isHex (c : Char) : Bool := c.isDigit || ('a' ≤ c && c ≤ 'f')

def hexOfLength (n : Nat) (s : String) : Bool :=
  s.toList.length == n && s.toList.all isHex

/-- An entry pinned: 64 hex characters of a SHA-256. -/
def Entry.pinned (e : Entry) : Bool := hexOfLength 64 e.sha256

/-- A card file the walk sees: its path, its extension, its bytes. -/
structure CardFile where
  path : String
  ext : String
  bytes : Nat
  deriving DecidableEq, Repr

/-- The manifest a card walk writes: one entry per selected file, its
hash filled at run time (empty here). -/
def manifest (included excluded : List String) (files : List CardFile) : List Entry :=
  (files.filter (fun f => selected included excluded f.ext)).map
    (fun f => { path := f.path, bytes := f.bytes, sha256 := "" })

/-- A selected file's extension is in the included list. -/
theorem selected_in_include (included excluded : List String) (ext : String)
    (h : selected included excluded ext = true) :
    (normExt ext) ∈ included := by
  simp only [selected, Bool.and_eq_true] at h
  exact List.contains_iff_mem.mp h.1

/-- A file whose extension is excluded is never selected. -/
theorem excluded_not_selected (included excluded : List String) (ext : String)
    (h : (normExt ext) ∈ excluded) : selected included excluded ext = false := by
  have hc : excluded.contains (normExt ext) = true := List.contains_iff_mem.mpr h
  unfold selected
  rw [hc]
  simp

/-- Every entry in the manifest names a selected file of the walk. -/
theorem manifest_paths_source (included excluded : List String) (files : List CardFile)
    (e : Entry) (h : e ∈ manifest included excluded files) :
    ∃ f ∈ files, selected included excluded f.ext = true ∧ e.path = f.path := by
  unfold manifest at h
  rw [List.mem_map] at h
  obtain ⟨f, hf, rfl⟩ := h
  rw [List.mem_filter] at hf
  exact ⟨f, hf.1, hf.2, rfl⟩

/-- A pinned entry's hash is 64 hex characters long. -/
theorem pinned_hash_wellformed (e : Entry) (h : e.pinned = true) :
    e.sha256.toList.length = 64 ∧ e.sha256.toList.all isHex = true := by
  simp only [Entry.pinned, hexOfLength, Bool.and_eq_true, beq_iff_eq] at h
  exact h

/-- The rule on the extensions a DJI card names: upper-case MP4 is the
same extension as the declared lower-case mp4, and LRF is excluded. -/
example : selected ["mp4", "jpg", "thm", "scr", "db"] ["lrf"] "MP4" = true := by native_decide
example : selected ["mp4", "jpg", "thm", "scr", "db"] ["lrf"] "JPG" = true := by native_decide
example : selected ["mp4", "jpg", "thm", "scr", "db"] ["lrf"] "LRF" = false := by native_decide
example : selected ["mp4", "jpg"] ["lrf"] "lrf" = false := by native_decide
example : selected ["mp4"] ["mp4"] "mp4" = false := by native_decide

end Kagamizo.DjiImport
