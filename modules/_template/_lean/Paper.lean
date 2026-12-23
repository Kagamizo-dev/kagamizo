/-
The example module's paper: every module's documentation lives here, in
Lean, checked by checks.paper-example (../../repo/papers.nix). Replace
"example" with the module name and each section's prose with the module's
real account; every section must be a paragraph (at least 280 characters)
and every claim cited; theorems must be exactly the module's theorems.
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "example",
  title := "The example module: the typed template every module inherits, a rule proved in Lean and a check that gates it",
  abstract := "Every module of this repository is its own independent pipeline: its own plan items, its own backlog, its own checks, its own Lean rule and its own Rust or Nix code. What modules share is the typed base of the module registry and the repository-wide gates that hold every commit. This template paper shows the shape every module's paper takes: the eleven sections the schema requires, the module's theorems explained one by one, its citations, and the checks and packages that gate it.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "A module is where work lives: each one is a self-contained, independent pipeline with its own declarations, its own Rust or Nix code, its own Lean rule and its own checks, so two modules can be worked on at once without either reading the other's state. Without a shared template every module would invent its own shape and its own gaps, and a new module would have to reverse-engineer what the repository expects from it. This module exists as that template: it shows the smallest complete module, the typed registry entry it inherits from the core, the rule and paper every module writes, and the check that fails the build when any of them is missing.",
      cites := ["nix", "lean"] },
    { kind := .lifecycle,
      body := "Declared: the module's identity is one entry in the typed registry (module.entries.example in meta.nix, checked against the directory name); its options are a typed submodule in default.nix; its plan items and decisions live in plan.nix and its backlog briefs in backlog.nix. Built: a Rust crate pinned by its Cargo.lock and wrapped with makeWrapper, a Lean rule in _lean/Example.lean and a paper in _lean/Paper.lean, both joined with the rendered facts by kagamizo.leanCheck. Run: the wrapper runs its declared command, the check tests the rule, and checks.paper-example holds the paper to the schema. Changed: a new option or rule is one declaration and a matching paper edit in the same commit. Retired: the module is deleted with its registry entry, plan items, backlog and paper together.",
      cites := ["nix", "lean"] },
    { kind := .pipeline,
      body := "Every push runs checks.example, which compiles the crate and runs its tests, and checks.example-rules, which renders the declared facts beside the Lean rule and has the kernel decide its theorems. checks.paper-example holds the paper to the module: all eleven sections in order, each a paragraph and cited, the theorem list exactly the module's theorems, and the checks, packages and teams it names all real. checks.module-contract holds the module to the template: a registry entry, a top-level Nix file, a library registration, a named check and a paper. The repo-wide gates hold the rest: checks.languages and languages-ratchet, checks.paths and paths-scan, checks.papers, checks.plan and checks.commit-lint. A CI pull request runs all of them; the pre-commit hook runs the fast subset.",
      cites := ["lean", "nix"] },
    { kind := .agents,
      body := "upkeep owns the template and the contract that enforces it, because the template is shared plumbing and changes to it change every module. Each module's own team owns the module: its options, its rule, its paper and its plan items. review and security read the paper and the check before a module is accepted. No lifecycle needs the owner for the template itself; a change to the registry type or to the gates is a core-framework change and needs the owner's approval, because otherwise an agent could weaken the check that holds every other module. The owner answers decisions recorded in the module's plan.nix and signs off the module's existence through the plan.",
      cites := ["nix"] },
    { kind := .tools,
      body := "The template uses the repository's own tools and no new ones: nixfmt formats the Nix declarations, statix and deadnix lint them, the lang-scan pre-commit hook checks the language rules and paths and syncs the generated module index, commit-lint checks the message, and kagamizo.leanCheck runs Lean over the rule and the paper. The module itself exposes whatever CLI or library its own purpose calls for, wrapped with makeWrapper over a pinned binary and using the declared paths and secretspec profiles; the template's example crate builds and prints its declared message so a new module has a working package from its first commit. No shell script of our own is written in Nix without a dated, owned exception in the language ratchet.",
      cites := ["nix", "lean"] },
    { kind := .data,
      body := "The data the template carries is only the shape: the typed registry entry (name, kind, title and an optional team), the typed options of the module, the declared facts rendered as Lean, and the paper's prose. The template stores no personal data and no secret; when a real module needs a secret, it declares it in secrets.profiles using the secret helper so the operations boundary proves its issuer and storage, and when it needs a path it declares it in paths.runState so the paths check proves it confined. The plan items and decisions are typed data too, owned by the module and aggregated by modules/plan; the backlog briefs are Markdown files under the module's _backlog directory.",
      cites := ["nix"] },
    { kind := .design,
      body := "Three layers, the same as every module. Lean states the rule and proves it: fits is a decidable predicate over the declared maximum and fits_length is its guarantee. Rust or Nix implements the rule against the declaration: the template's crate reads its declaration baked in as a compile-time constant so the binary and the Nix module cannot disagree. Nix pins and packages both: the crate's Cargo.lock pins its dependencies, makeWrapper sets exactly the PATH it needs, and kagamizo.leanCheck joins the Lean file with the facts rendered from the Nix declaration. The registry entry is what makes the module part of the whole: modules/core declares the option type, modules/repo/contract.nix checks every module directory against it, and no module may declare another module's identity.",
      cites := ["nix", "lean"] },
    { kind := .guarantees,
      body := "fits_length: a message the rule accepts is no longer than the declared maximum maxLen, proved once in Lean and tested in the crate against the same boundary cases. checks.example runs the crate's tests, checks.example-rules decides the theorem over the declared facts, and checks.paper-example holds the paper to the schema. Beyond this module, checks.module-contract decides that every module directory has its registry entry, its Nix file, its library entry, a paper and a named check, with the legacy counts ratcheting down; checks.languages-ratchet proves the language exceptions only shrink; checks.plan proves the plan acyclic and every brief attached to one item. Together these close the class of mistake where a module is added but not wired into the repository.",
      cites := ["lean", "nix"] },
    { kind := .performance,
      body := "The template declares no performance target of its own, and a new module should declare one only when something measurable is worth keeping: then it adds the target to modules/perf/targets.nix and explains it in its paper. What the template controls is the cost of the gates: checks.example is a small Rust test binary and runs in seconds; checks.example-rules and checks.paper-example are Lean decisions over a handful of facts; checks.module-contract decides one row per module and grows with the number of modules, not with their code. The repository builds with the shared cache so unchanged modules are pulled, never rebuilt, which is what keeps many independent module pipelines affordable.",
      cites := ["lean"] },
    { kind := .priorWork,
      body := "The template follows the repository's own pattern from modules/media-yt, modules/migration and modules/dji-import, which each put their Lean rule, Rust crate, paper and check beside each other, and the owner's rule of 2026-11-06 that every module justifies itself in a Lean paper. It borrows the dendritic flake-parts layout (import-tree: every file is a module) and the registry pattern: declare in the module, aggregate centrally, as shell.apps, secrets.profiles and ci.workflows already do. Lean 4 makes the rule a kernel-checked theorem rather than a convention, and Dolstra's purely functional deployment is why a declaration, a pinned lock and a rendered fact set can be trusted to describe what runs.",
      cites := ["lean", "nix"] },
    { kind := .gaps,
      body := "The template itself is a snapshot: when the shared registry type or the gates change, the template and this paper change in the same commit, and nothing but review holds them together yet. A new module can still copy the template by hand and forget a field; the contract check catches every missing required piece, but a scaffolder that writes the module from one command is still to write. The legacy debt the contract ratchets (paperless modules, missing named checks, missing library entries) is real work recorded in each module's paper and in the plan; it does not shrink by itself. And the framework JSON baselines are still edited as files: moving them into typed Nix declarations the kernel verifies is the next step on the enforcement roadmap.",
      cites := ["nix", "lean"] }
  ],
  citations := [
    { key := "lean", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021, source := .doi "10.1007/978-3-030-79876-5_37" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" }
  ],
  theorems := ["fits_length"],
  perf := [],
  checks := ["example-rules", "paper-example", "module-contract", "languages", "paths", "papers", "plan"],
  packages := ["example"],
  agents := ["upkeep"]
}
