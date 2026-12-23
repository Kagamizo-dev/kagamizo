/-
The paths module's paper: every filesystem path the repository touches as a
typed value, with the theorem that no declaration can escape its root.
Checked by checks.paper-paths (modules/repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "paths",
  title := "Every filesystem path as a typed value: a closed set of roots, no literal and no variable, and a proof that no path can escape",
  abstract := "The paths module declares every filesystem path the repository reads or writes as a value typed by its root and validated segments, and every environment variable that carries a path as a binding to one of those declarations. Lean proves, for any declaration, that the path stays under its root and never introduces a parent segment; Nix decides that every declared path is canonical and that every bound variable names a declared path; and lang-scan refuses any new raw absolute-path literal or path-variable read outside the declarations, with a baseline that may only shrink.",
  authors := ["upkeep", "review"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "Filesystem paths were the last thing in the repository that was assumed rather than declared: a wrapper read $HOME or $XDG_STATE_HOME and hoped, a service hard-coded /var/lib/..., and a VM tested /tmp/shared although Steam's own bubblewrap replaces /tmp with a private tmpfs. A path assumption fails silently and far from its cause: the Steam profile downloaded its client into a directory nothing else could see, then reported steamwebhelper missing. This module removes the assumption: every path is a declaration with a root, segments and a kind, every variable that carries one is bound to a declaration, and nothing else in the tree may name an absolute path.",
      cites := ["dolstra-thesis", "xdg"] },
    { kind := .lifecycle,
      body := "Declared: paths.runState.<name> = { root; segments; kind; why; } and paths.env.<name> = { var; target; why; } in paths.nix and in each module's own declaration file (modules/steam/paths.nix for the Steam profile). roots and envVars are closed lists, so a wrong root or a wrong variable fails evaluation and names the field. Checked: checks.paths by Lean, checks.paths-scan by lang-scan, both on every push and in the pre-commit hook. Changed: a new path is one declaration in the module that uses it; a changed root or segment is a reviewable diff and reruns both checks. Retired: a declaration nothing uses is removed with its user; lang-scan's stale list reports a baseline entry that no longer has a raw path, and Lean reports a binding that names no declaration.",
      cites := ["dolstra-thesis", "lean4"] },
    { kind := .pipeline,
      body := "checks.paths renders the declarations as Lean facts and has the kernel decide declared_canonical, declared_confined, declared_named and env_bound. checks.paths-scan runs lang-scan over the tree: it counts raw absolute-path literals (a quoted string starting with a declared root) and reads of the declared path variables, and it fails for a file with no baseline entry, for a file above its baseline, and for a stale baseline entry; the same scan runs inside lang-scan check, which the pre-commit hook installs as .git/hooks/pre-commit. The baseline in modules/repo/_json/path-baseline.json is generated with lang-scan paths-baseline and committed, so the backlog of files still holding raw paths can only shrink. Modules bake their declared path into the Rust they build as a compile-time constant, so the program has no literal and no variable to read.",
      cites := ["lean4", "dolstra-thesis"] },
    { kind := .agents,
      body := "upkeep owns the model and the ratchet: the closed roots, the segment validation, the Lean facts and lang-scan's scan and baseline. review holds every change to a declaration to the checks and to the language rule. A module's own team (for the Steam profile, upkeep with design) declares the paths it uses, next to the code that uses them, so a reviewer sees the path and its reason in the same commit. No agent holds a grant that a path implies: paths are not secrets, and nothing here reaches an account. The rule the teams work under is that a path is data, never a convention: a new absolute literal in a wrapper is a review failure, not a style note.",
      cites := ["xdg", "dolstra-thesis"] },
    { kind := .tools,
      body := "Nix's module system is the declaration surface: paths.runState and paths.env are options with enums and validated segments, and the read-only path field builds the absolute path from the root and segments. Rust consumes it: Nix bakes each declared path into the binary as a compile-time constant (STEAM_VM_WORK_DIR, STEAM_LOGIN_DIR, STEAM_KVM and so on), so the launcher and the guest session read a constant and never an environment variable. lang-scan is the enforcement tool: language scanning, doc syncing, hygiene, formatting, and now the path scan, in one binary installed as the pre-commit hook. Lean is the proof tool: the declarations become facts and the kernel decides them without a build-time test runner.",
      cites := ["lean4", "dolstra-thesis"] },
    { kind := .data,
      body := "The data is the declaration set: for each path its name, its root from the closed list, its validated segments, its kind and why it exists; for each variable its name from the closed list, the declared path it carries, and why. The scan's data is the baseline (path to a count of raw literals and variable reads) and the policy (the roots, the variable names, and the files allowed to hold raw prefixes, which are the declarations themselves). Nothing personal is stored; a path may name a user directory, as /home/user does, and that is a declaration rather than a guess. The repository is public and the declarations are public with it.",
      cites := ["xdg", "dolstra-thesis"] },
    { kind := .design,
      body := "Three layers. Lean (Paths.lean) models a path as a root plus segments and states the rule: canonical (no empty, dot or dotdot segment) and confined (the full path begins with its root's segments). The structural theorems are the guarantee: startsWith_append proves any root is a prefix of root plus anything, so confined_any holds for every declaration without a decision procedure; canonical_no_parent proves a canonical path has no parent segment; bound_exists proves a bound variable names a real declaration; every_declaration_confined restates the critical property for the whole set. Nix validates the same rules at evaluation time (segment pattern, closed roots, closed variables) so a wrong declaration fails before Lean runs. Rust's lang-scan enforces the only remaining hole: a literal written by hand, refused by count against a committed baseline.",
      cites := ["lean4", "dolstra-thesis"] },
    { kind := .guarantees,
      body := "checks.paths decides declared_canonical, declared_confined, declared_named and env_bound for the repository's declarations. The general theorems in Paths.lean explain them: startsWith_append and confined_any make confinement structural, so no declaration can address anything outside its root whatever segments it names; canonical_no_parent and no_escape make a parent segment impossible in a canonical declaration, so a path cannot climb out; bound_exists makes every environment variable resolve to a declaration that exists, so a variable is never read as a path on its own; every_declaration_confined states the same for every member of the set. Together they close the class of bug the Steam profile hit: a path that is real to one namespace and invisible to another.",
      cites := ["lean4", "xdg"] },
    { kind := .performance,
      body := "No perf target is declared for this module. The checks are cheap by construction: Lean decides a list of declarations whose size grows with the number of declared paths (tens today), lang-scan walks the tree once alongside its language scan, and the baseline is a small JSON map. What would move the number is the tree's size, not the declarations: the scan reads every .rs, .lean and .nix file once, and the same walk already runs for the language check, so the path scan adds a second pass over the same strings. The baseline generated on 2026-12-23 holds 33 files across the repository, all older code to be migrated.",
      cites := ["dolstra-thesis"] },
    { kind := .priorWork,
      body := "The XDG Base Directory Specification and freedesktop.org's basedir convention define where per-user data belongs, and the failure this module prevents is exactly the one they warn about: a program that derives a location from the environment reaches a different place depending on who started it. Fossil and its checkout database, and every language's notion of a declared resource directory, take the other route: a path is part of the definition, not of the process. Nix's purely functional deployment, as Dolstra describes, already treats paths as values that exist before anything runs; this module applies the same idea to the paths software writes at run time, and Lean 4 makes the containment property a kernel-checked theorem rather than a convention.",
      cites := ["xdg", "dolstra-thesis", "lean4"] },
    { kind := .gaps,
      body := "The baseline holds 33 files with raw paths today, nearly all older code: the Yoga installer, the host's services, the media and agent modules. They are covered by the ratchet and must be migrated module by module, which is the next work: each file's literals become declarations and its baseline entry is deleted. The scan counts patterns rather than parsing, so a path built by concatenation at run time can evade it; the declaration set is complete for the Steam profile, which is the first module on the model. Paths inside a pinned upstream program's own configuration are not covered, and are treated as that program's data. A perf target for the scan is a gap.",
      cites := ["xdg", "dolstra-thesis"] }
  ],
  citations := [
    { key := "xdg", title := "XDG Base Directory Specification", authors := ["freedesktop.org"], year := 2012,
      source := .url "https://specifications.freedesktop.org/basedir-spec/latest/" },
    { key := "dolstra-thesis", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006,
      source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "lean4", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021,
      source := .doi "10.1007/978-3-030-79876-5_37" }
  ],
  theorems := ["startsWith_append", "confined_any", "canonical_no_parent", "bound_exists", "every_declaration_confined", "no_escape"],
  perf := [],
  checks := ["paths", "paths-scan", "paper-paths"],
  packages := [],
  agents := ["upkeep", "review"]
}
