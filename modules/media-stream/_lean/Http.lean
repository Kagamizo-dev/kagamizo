/-
The media-stream serving rule (modules/media-stream): request targets are
split into path segments and refused when any segment is `.`, `..`, contains
`%` or `\`; byte ranges clamp to the file length. The Rust `safe_segments`
and `clip_range` implement the same rule, and the HTTP test exercises both.
-/
namespace Kagamizo.MediaStream

/-- The path part of a request target, before any query string. -/
def pathPart (target : String) : String :=
  match target.splitOn "?" with
  | p :: _ => p
  | [] => target

/-- Split a target path on `/`, dropping empty pieces. -/
def splitPath (target : String) : List String :=
  ((pathPart target).splitOn "/").filter (fun s => !s.isEmpty)

/-- Is one path segment safe? Refuses parent/current, percent-decoding and
    Windows separator tricks. -/
def safeSegment (s : String) : Bool :=
  s != "." && s != ".." && !s.contains '%' && !s.contains '\\'

/-- The server's path gate: `some` segments only when every segment is safe. -/
def safePath (target : String) : Option (List String) :=
  if (splitPath target).all safeSegment then some (splitPath target) else none

/-- A safe path never contains a parent-directory segment, so the resolved
    filesystem path stays under the served root. -/
theorem safePath_no_parent {target : String} {segs : List String}
    (h : safePath target = some segs) : ".." ∉ segs := by
  unfold safePath at h
  split at h
  · rename_i hall
    simp at h
    subst h
    simp only [List.all_eq_true, safeSegment, Bool.and_eq_true,
      bne_iff_ne] at hall
    intro hmem
    have hs := hall ".." hmem
    simp [safeSegment] at hs
  · simp at h

/-- Clamp an inclusive byte range to `[0, len - 1]`. -/
def clipRange (len start endIncl : Nat) : Nat × Nat :=
  (min start (len - 1), min endIncl (len - 1))

/-- Both ends of a clamped range are within the file length, so no slice can
    run past the bytes served. -/
theorem range_min_le_len (len start endIncl : Nat) :
    (clipRange len start endIncl).1 ≤ len ∧ (clipRange len start endIncl).2 ≤ len := by
  unfold clipRange
  constructor <;> exact Nat.le_trans (Nat.min_le_right _ _) (Nat.sub_le _ _)

/-- Rejected examples the Rust tests walk too. -/
example : safeSegment ".." = false := by native_decide
example : safeSegment "%2e" = false := by native_decide
example : safeSegment "clip.mp4" = true := by native_decide
example : clipRange 10 5 999 = (5, 9) := by native_decide

end Kagamizo.MediaStream
