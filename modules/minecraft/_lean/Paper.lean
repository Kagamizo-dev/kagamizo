/-
The minecraft module's paper: Prism Launcher with a current Java runtime
declared as a NixOS module and exposed in the shell's play shelf and system
settings row. Checked by checks.paper-minecraft (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "minecraft",
  title := "Minecraft on the owner's machine: Prism Launcher and a current Java runtime as a declared NixOS module and shell app",
  abstract := "Minecraft is a desktop application the owner runs on the Yoga, and installing it by hand would leave the launcher and its Java runtime outside the declared system where updates and rebuilds cannot see them. This module declares the machine's Minecraft support as one NixOS module that installs Prism Launcher and JDK 21 from the pinned nixpkgs, registers the module in the flake, and exposes the launcher in the shell's play shelf and system settings row. It builds no custom package and proves no theorem; its guarantee is that the launcher and runtime arrive with the rest of the declared system and can be removed the same way.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "The owner plays Minecraft on the Yoga, and recent Minecraft releases need a current Java runtime. A launcher downloaded by hand, a runtime installed outside the Nix store and an update process outside the rebuild would drift from the rest of the machine, and the desktop shell would have no declared way to show or remove the application. The module exists to make that small surface declared: it installs Prism Launcher and JDK 21 as system packages through a NixOS module, registers that module in the flake, and adds a shell app entry and a system settings row so the launcher is visible where the other desktop applications live. It deliberately does not manage game accounts, worlds or modpacks.",
      cites := ["nixos", "prismlauncher", "nix"] },
    { kind := .lifecycle,
      body := "Declared: modules/minecraft/minecraft.nix exports flake.nixosModules.minecraft pointing at _nixos.nix, which adds prismlauncher and jdk21 from nixpkgs to environment.systemPackages; library.nix adds shell.base.minecraft under the system section and shell.apps.minecraft on the play shelf with kind native, command prismlauncher and target yoga-c940; meta.nix registers the module entry kind app. Built: no custom package, only the pinned nixpkgs derivations selected by the host's NixOS configuration. Run: the user starts Prism Launcher from the shell or desktop; its instances, accounts and saves live in the user's home, not in the repository or the store. Changed: a nixpkgs update or a declaration edit and a rebuild. Retired: remove the module import from the host and the shell entries disappear with the next rebuild.",
      cites := ["nixos", "nix", "prismlauncher"] },
    { kind := .pipeline,
      body := "The module defines no package, no Lean theorem and no module-specific check. Its pipeline is the repository's shared ones: checks.paper-minecraft holds this paper to the module, checks.languages and checks.languages-ratchet keep the module in Nix only, checks.paths and checks.paths-scan hold its declared paths, and checks.module-contract checks that the meta and library entries match the module registry contract. The NixOS module is only evaluated when a host imports flake.nixosModules.minecraft; the Yoga's configuration includes the shell app entry. Because the module holds no secrets, no network service, no systemd unit and no generated data, there is no runtime check or smoke test in CI, and no live Minecraft launch is performed by the build.",
      cites := ["nixos", "nix", "prismlauncher"] },
    { kind := .agents,
      body := "upkeep owns the module and its shell and registry entries, and review holds the small declaration because a wrong package or target name silently removes the launcher from the owner's desktop or installs a runtime that recent Minecraft versions refuse. security has no special concern here: the module installs two public nixpkgs packages, opens no port, creates no account or credential and stores no data, and Prism Launcher's own account sign-in is the user's action inside the application. The owner uses the launcher and chooses accounts, worlds and modpacks; no agent acts on the Minecraft account. No lifecycle step needs the owner beyond running a rebuild and launching the game, and no governance action is declared because the module touches neither money nor mail.",
      cites := ["prismlauncher", "nixos"] },
    { kind := .tools,
      body := "The tools are the two packages from nixpkgs: prismlauncher, an open-source Minecraft launcher that manages instances, mod loaders and accounts, and jdk21, the Java runtime that current Minecraft versions require. The shell app entry names prismlauncher as its command, marks the app native and targets the yoga-c940 machine, and the settings row points at the same module so the application appears both in the play shelf and under system settings. The repository adds no wrapper script, no configuration file and no mod manager of its own: Prism Launcher's first-run setup, Java selection and instance directory stay in the user's home as ordinary desktop state. The module itself exposes no command-line tool, no daemon and no network listener.",
      cites := ["prismlauncher", "openjdk", "nixos"] },
    { kind := .data,
      body := "The repository holds only the declaration: the module entry in meta.nix, the shell base row and app card in library.nix, the flake module export in minecraft.nix and the two-package list in _nixos.nix. No game file, world, screenshot, modpack, account credential or launcher configuration is stored or generated by the module. At runtime Prism Launcher writes its instances, settings and downloaded game assets under the user's home directory, and the Java runtime lives read-only in the Nix store. The module reads no dataset and has no cadence; its inputs are the pinned nixpkgs revision and the host's NixOS configuration. Because nothing private is declared, there is no secret profile and no data licence beyond the upstream packages' own open-source licences.",
      cites := ["nixos", "prismlauncher", "minecraft"] },
    { kind := .design,
      body := "The design is intentionally one file of two packages plus registry entries. A NixOS module is the repository's unit of host configuration, so Minecraft support is a flake.nixosModules export whose implementation adds prismlauncher and jdk21 to environment.systemPackages; hosts choose whether to import it. Keeping the version selection in nixpkgs rather than a custom derivation means the launcher and runtime follow the same pinned channel and cache as the rest of the system, and no build code is maintained. The shell library entries are separate declarations so the desktop can show the app without the host module knowing about the shell, and the meta entry gives the module registry its kind and title. The target list limits the app card to the Yoga where the owner plays.",
      cites := ["nixos", "nix", "prismlauncher", "openjdk"] },
    { kind := .guarantees,
      body := "The module declares no Lean theorems and no perf targets; its guarantees are structural and enforced by evaluation rather than proved. Because prismlauncher and jdk21 are listed in environment.systemPackages of an imported NixOS module, a successful system build guarantees both derivations are present in the machine's profile at the pinned nixpkgs revision, and removing the import removes them. checks.module-contract holds the registry entry, checks.languages and checks.languages-ratchet hold the module to Nix, checks.paths and checks.paths-scan hold its files in the declared tree, and checks.paper-minecraft holds this paper to the module's empty theorem, perf and package lists. There is no runtime theorem about the game or the launcher, and the paper says so rather than claiming one.",
      cites := ["nixos", "nix", "lean"] },
    { kind := .performance,
      body := "No perf target is declared for this module. It builds no custom package, runs no benchmark and adds no service, so there is no measured build or runtime number to track. The practical costs are inherited from nixpkgs: a system rebuild downloads or substitutes Prism Launcher and JDK 21 from the binary cache, and launching the game uses the machine's own CPU, memory and GPU. The module does not pin a Minecraft version, a mod loader or a JVM heap size, so startup time and memory use move with the launcher's and the game's own settings rather than with anything in this repository. The only check that runs on every push is the paper check and the shared language, path and module-contract checks, all of which take seconds.",
      cites := ["nixos", "prismlauncher", "openjdk"] },
    { kind := .priorWork,
      body := "The module rests on Prism Launcher, the open-source launcher the owner uses, and on the OpenJDK 21 runtime that recent Minecraft Java Edition releases target. NixOS's module system and package set supply both packages and the environment.systemPackages mechanism, following the purely functional deployment model in which the machine's software set is a function of its declarations. The repository's shell library and module registry give the desktop card and settings row their standard shape, and the module follows the same minimal pattern as other small application modules: one NixOS module, one library entry, one meta entry, no bespoke wrapper. Minecraft itself is Mojang Studios' game; the module only declares how it is launched on the owner's machine and stores nothing of the game.",
      cites := ["prismlauncher", "openjdk", "nixos", "nix", "minecraft"] },
    { kind := .gaps,
      body := "Four gaps remain, all deliberate. First, the module declares no Minecraft version, mod loader, modpack or JVM options: Prism Launcher's instances and settings live in the user's home, so a fresh machine starts with an empty launcher and the owner recreates or imports instances by hand. Second, it pins no launcher configuration and opens no account flow, so Microsoft sign-in and Java selection remain manual inside Prism Launcher. Third, the shell app card targets only yoga-c940 and there is no check that the two packages actually start the game, only the shared paper, language, path and module-contract checks. Fourth, if the owner later wants reproducible instances or a shared modpack, the natural next step is a declared Prism Launcher instance directory or a NixOS module option for it; nothing of that kind is planned today.",
      cites := ["prismlauncher", "nixos", "minecraft"] }
  ],
  citations := [
    { key := "lean", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021, source := .doi "10.1007/978-3-030-79876-5_37" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "nixos", title := "NixOS Manual", authors := ["NixOS contributors"], year := 2026, source := .url "https://nixos.org/manual/nixos/stable/" },
    { key := "prismlauncher", title := "Prism Launcher documentation", authors := ["Prism Launcher contributors"], year := 2026, source := .url "https://prismlauncher.org/" },
    { key := "openjdk", title := "OpenJDK JDK 21 Documentation", authors := ["OpenJDK"], year := 2023, source := .url "https://openjdk.org/projects/jdk/21/" },
    { key := "minecraft", title := "Minecraft: Java Edition", authors := ["Mojang Studios"], year := 2026, source := .url "https://www.minecraft.net/" }
  ],
  theorems := [],
  perf := [],
  checks := ["paper-minecraft", "languages", "languages-ratchet", "paths", "paths-scan", "module-contract"],
  packages := [],
  agents := ["upkeep", "review"]
}
