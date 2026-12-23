/-
The media-yt provider boundary (modules/media-yt): a URL may reach the
pinned yt-dlp only when its host is declared by a provider in the Nix
module. A declared host is either an exact hostname or `*.suffix`, which
matches a proper subdomain and never the bare suffix or a lookalike.

`hostMatches` and `allowed` are the rule the Rust `host_matches`/`allowed_host`
implement. The theorems state what the gate guarantees: an allowed host is
witnessed by a declared pattern that matches it, and an empty declaration
allows nothing.
-/
namespace Kagamizo.MediaYt

/-- Does `host` end with `.` followed by `suffix`? -/
def hasDotSuffix (host suffix : String) : Bool :=
  host.endsWith ("." ++ suffix)

/-- One declared host pattern matches one hostname. -/
def hostMatches (pattern host : String) : Bool :=
  if pattern.startsWith "*." then
    let suffix := (pattern.drop 2).toString
    hasDotSuffix host suffix && host.length > suffix.length + 1
  else
    pattern == host

/-- A host is allowed when some declared pattern matches it. -/
def allowed (patterns : List String) (host : String) : Bool :=
  patterns.any (fun p => hostMatches p host)

/-- An allowed host is witnessed by a pattern in the declaration. -/
theorem allowed_witnessed {patterns : List String} {host : String}
    (h : allowed patterns host = true) :
    ∃ p, p ∈ patterns ∧ hostMatches p host = true := by
  simp only [allowed, List.any_eq_true] at h
  exact h

/-- An empty host declaration admits nothing. -/
theorem empty_allows_nothing (host : String) : allowed [] host = false := by
  simp [allowed]

/-- An exact declaration matches itself. -/
example : hostMatches "youtube.com" "youtube.com" = true := by native_decide

/-- Wildcard patterns match a proper subdomain, never the bare suffix or a
    lookalike. -/
example : hostMatches "*.youtube.com" "www.youtube.com" = true := by native_decide
example : hostMatches "*.youtube.com" "youtube.com" = false := by native_decide
example : hostMatches "*.youtube.com" "evilyoutube.com" = false := by native_decide
example : allowed ["youtube.com", "*.youtube.com"] "www.youtube.com" = true := by native_decide
example : allowed ["*.youtube.com"] "youtube.com" = false := by native_decide
example : allowed [] "www.youtube.com" = false := by native_decide

end Kagamizo.MediaYt
