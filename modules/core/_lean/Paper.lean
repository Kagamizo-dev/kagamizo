/-
The core module's paper: the flake's single system, pinned nixpkgs and
formatter, and the typed module registry every module declares itself in.
Checked by checks.paper-core (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "core",
  title := "Core: the flake's single system, pinned nixpkgs and formatter, and the typed module registry every module declares itself in",
  abstract := "Every module in the repository needs a shared floor: one declared system, one pinned nixpkgs instance, one formatter, and one typed place to say what each module is called and what kind of thing it is. This module provides that plumbing and the module registry. Each module declares its identity once in its own meta.nix as a title, a kind among app, provider, tool and framework, and an optional owning team; checks.module-contract holds every module directory to that rule, and core fixes the evaluation system to x86_64-linux with nixfmt as the formatter.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "A repository of dozens of modules needs shared plumbing that every module can rely on and that cannot drift between modules. Without core, each module would pick its own system, import its own nixpkgs or formatter, and describe itself in ad hoc files or not at all, so the shell, the plan and the contract check would have no single source of truth for a module's name, kind or owning team. This module supplies the floor: it fixes the flake's evaluation system to x86_64-linux, imports the pinned nixpkgs for that system, sets nixfmt as the formatter, and defines the typed module registry option that every module writes once in its own meta.nix. It also declares core's own identity as framework plumbing and registers core in the shell's library.",
      cites := ["nix", "nixpkgs"] },
    { kind := .lifecycle,
      body := "Declared: core.nix declares options.module.entries as an attribute set of submodules with title, kind and team; every module directory declares module.entries.<name> in its meta.nix, and the module template shows the pattern. config fixes systems to x86_64-linux, sets perSystem's _module.args.pkgs by importing the flake's nixpkgs input for that system, and sets formatter to pkgs.nixfmt. Built: module entries are evaluated as part of the flake's top-level configuration and consumed by the shell, plan and contract checks; the formatter is built from the pinned nixpkgs. Run: checks.module-contract validates every module directory against the registry, and the formatter is run on Nix files. Changed: a module's title or kind is an edit to its meta.nix; adding a module adds a meta.nix and template files. Retired: deleting a module directory removes its entry.",
      cites := ["nix", "flakes", "nixfmt"] },
    { kind := .pipeline,
      body := "core is the plumbing every check evaluates on top of. checks.module-contract is the Lean check that holds each module directory to the contract: it requires a module's identity to be declared once in its own meta.nix and forbids other files from declaring that identity, using the typed module.entries option defined here. checks.papers reads the same module directory list and checks each paper against the repository facts; checks.paths and checks.paths-scan validate declared paths; checks.languages and checks.languages-ratchet keep the implementation languages bounded. The module's single system choice means all checks and packages are produced for x86_64-linux, matching CI and cloud sessions, while the Raspberry Pi images are declared separately in rpi5 as aarch64 outputs. The flake formatter uses the pinned nixfmt, and the flake's own checks evaluate perSystem for this one system.",
      cites := ["nix", "flakes"] },
    { kind := .agents,
      body := "upkeep owns core: the option schema, the system choice, the nixpkgs import and the formatter. review holds the registry contract and its schema because changing the kind enum, the team field or the module-contract rule affects every module in the repository and the shell's navigation. Every module's owning team supplies its own meta.nix title and kind through that module's maintenance, while core only types and validates the entries. No lifecycle step needs the owner: the module has no credentials, no accounts and no deployed service, and changing the system list or formatter is an ordinary reviewed Nix change. The module's shell library entry is a base row under System describing the flake-wide plumbing every module stands on.",
      cites := ["nix-modules", "nix"] },
    { kind := .tools,
      body := "The module exposes one typed option namespace, module.entries, whose entries have a title string, a kind enum of app, provider, tool or framework defaulting to app, and an optional team string. Consumers read module.entries to render the shell, plan and module contract. The module also supplies the per-system package set by importing the pinned nixpkgs input for x86_64-linux, and sets the flake formatter to nixfmt, so running the formatter uses the repository's pinned version. The module has no CLI binary or package of its own; its tools are the Nix module system options and the checks that read them. The module's library.nix registers core as a base Settings row under System with the description that it is the flake-wide plumbing every module stands on.",
      cites := ["nixpkgs", "nixfmt"] },
    { kind := .data,
      body := "The data is the module registry: one entry per module directory, each with a title that the shell and plan display, a kind that classifies it as app, provider, tool or framework, and an optional team naming the chartered owner when one is declared. The registry has no secrets, no user data and no external dataset. The other declared values are the systems list containing x86_64-linux, the pinned nixpkgs input recorded in flake.lock, and the formatter name nixfmt. The module's own entry says core is a framework titled flake-wide plumbing every module stands on, and its shell library row places it in the system section. Every module's meta.nix is the single place its identity lives, so there is no duplicate registry file to keep in sync.",
      cites := ["flakes", "nixpkgs"] },
    { kind := .design,
      body := "The design is deliberately small and uses the Nix module system's own types. module.entries is types.attrsOf over a submodule with a required non-empty string title, a closed enum kind defaulting to app, and a nullable string team; invalid kinds or non-string titles fail evaluation. The kind vocabulary is documented in the option description: app for a user-facing app or device, provider for an account or service inside an app, tool for a CLI or library, and framework for shared plumbing and enforcement. Each module's meta.nix declares only its own entry, so identity is co-located with the module and checks.module-contract can reject declarations elsewhere. systems is fixed to x86_64-linux rather than left open, perSystem imports inputs.nixpkgs for that system, and formatter uses pkgs.nixfmt so formatting is reproducible from the lock.",
      cites := ["nix", "nix-modules", "flakes"] },
    { kind := .guarantees,
      body := "The module states no Lean theorems itself. Its guarantees come from the Nix type system and checks.module-contract: every module.entries value must supply a title and a kind from the closed four-value enum; a module cannot declare an unknown kind or omit its title without failing evaluation; team is optional but must be a string when present; systems is the single value x86_64-linux, so all per-system outputs share one architecture; pkgs comes from the flake's pinned nixpkgs input, so package versions are locked; and the formatter is nixfmt from that same pinned set. checks.module-contract additionally enforces the structural rule that every module directory has exactly one identity declaration in its meta.nix and that no other file claims it, keeping the registry complete and unambiguous.",
      cites := ["nix", "nix-modules"] },
    { kind := .performance,
      body := "No perf target is declared. Core is evaluated once per flake invocation: declaring one system means perSystem outputs are instantiated only for x86_64-linux, which avoids evaluating packages and checks for other architectures, and importing the pinned nixpkgs once per system keeps evaluation predictable. The module adds no runtime process, no service and no build artifact beyond what nixpkgs provides. The registry is an attribute set of a few dozen small submodules, so its evaluation cost is negligible compared with building packages or running Lean checks. Because the module's purpose is plumbing, its performance property is simply that it does not multiply evaluation work across systems and does not duplicate package sets.",
      cites := ["nixpkgs", "nix"] },
    { kind := .priorWork,
      body := "The module rests on Dolstra's purely functional software deployment model and the NixOS module system, whose option and submodule types are used to type the registry and the per-system package set. Nix flakes provide the pinned inputs, the per-system output structure and the lock file from which nixpkgs is imported. The Nixpkgs manual documents the package set and its formatter tools, and nixfmt is the formatter the flake pins. Fixing a single system follows the flake convention of declaring outputs per system while keeping CI and cloud sessions on one architecture, with cross-architecture images handled by their own module. The rule that each module declares its identity once in its own file follows the repository's preference for co-located declarations over central lists.",
      cites := ["nix", "nix-modules", "flakes", "nixpkgs", "nixfmt"] },
    { kind := .gaps,
      body := "Several gaps remain. First, core has no Lean model and no module-specific Lean check; its guarantees are the Nix type system and checks.module-contract, which is structural. Second, the flake evaluates only x86_64-linux, so the aarch64 Raspberry Pi images live in a separate module rather than sharing per-system outputs here; adding a second system would require revisiting that split. Third, the team field on module.entries is optional and unconstrained by a Nix enum, so a typo in an owning team is not caught at this module's schema level, unlike the kind field. Fourth, core does not itself enforce shell library rows or plan entries for modules, leaving those to their own checks. Fifth, the registry is not rendered into a single generated index document; consumers read the option directly.",
      cites := ["nix", "flakes"] }
  ],
  citations := [
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "nix-modules", title := "NixOS manual: Writing NixOS modules", authors := ["NixOS contributors"], year := 2026, source := .url "https://nixos.org/manual/nixos/stable/" },
    { key := "flakes", title := "Nix flakes", authors := ["NixOS contributors"], year := 2026, source := .url "https://nix.dev/concepts/flakes" },
    { key := "nixpkgs", title := "Nixpkgs manual", authors := ["NixOS contributors"], year := 2026, source := .url "https://nixos.org/manual/nixpkgs/stable/" },
    { key := "nixfmt", title := "nixfmt: The official formatter for Nix code", authors := ["NixOS"], year := 2026, source := .url "https://github.com/NixOS/nixfmt" }
  ],
  theorems := [],
  perf := [],
  checks := ["module-contract", "papers", "formatting"],
  packages := [],
  agents := ["upkeep", "review"]
}
