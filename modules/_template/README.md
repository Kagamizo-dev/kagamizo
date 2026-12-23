# The golden module template

Every module is an independent pipeline: its own typed identity, its own
plan items and decisions, its own backlog briefs, its own Lean rule and
paper, its own Rust crate and its own checks. What modules share is the
typed base type of the registry (`module.entries`, declared in
`modules/core/core.nix`) and the repo-wide gates (`modules/repo`).

Copy this directory to `modules/<name>/` (renaming `example` to `<name>`
everywhere) and keep every file:

| File | What it is |
|---|---|
| `meta.nix` | `module.entries.<name>` — the typed identity (kind, title, optional team) |
| `library.nix` | the shell registration (`shell.base`/`shell.apps`/`shell.services`) |
| `default.nix` | typed options, the package (Rust crate, makeWrapper) and checks |
| `_lean/<Name>.lean` | the module's rule and its theorems |
| `_lean/Paper.lean` | the module's paper: 11 sections, citations, exact theorems |
| `_src/` | the Rust crate with its `Cargo.lock` and tests |
| `plan.nix` | the module's `plan.items` and `plan.decisions` |
| `backlog.nix` + `_backlog/` | the module's briefs (`agents.backlog.<team>/<topic>`) |

`modules/dji-import` is the worked example (Rust crate with tests, a Lean
rule, a paper, a plan item, a secrets profile and a governance action).

A new module passes `nix build .#checks.module-contract
.#checks.paper-<name> .#checks.<name> .#checks.<name>-rules
.#checks.languages .#checks.paths .#checks.plan` and `nix run .#lang-scan --
check .` before it is committed. Framework files (`modules/repo/**`,
`modules/core/**`, `modules/_lib/**`, `modules/governance/**`, `AGENTS.md`,
`flake.nix`) are owner-gated in `modules/governance/changes.nix`; an agent
does not change them.
