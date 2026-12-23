/-
The tools module's paper: the small shared base of command-line tools
(git, vim, htop and the Proton Pass client) every image that imports it
carries. Checked by checks.paper-tools (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "tools",
  title := "The base command-line tools every image carries: git, vim, htop and the Proton Pass client in one NixOS module",
  abstract := "The tools module is the small base layer every image built on this repository carries: git, vim, htop and the Proton Pass command-line client, installed through one NixOS module so a fresh console has version control, an editor, process visibility and the sign-in path to credentials without any per-image script.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "A newly booted or freshly installed machine is only usable if its first console has the basic tools an operator needs before anything else is configured. The tools module declares that base in one place: git for the repository and history, vim as a dependable terminal editor, htop to see what the machine is doing, and proton-pass-cli because pass-cli login prints a URL the owner can approve on a phone, which is how the repository's credential flow starts. Keeping the list small and shared means images agree on the baseline and a missing editor or credential client is a declaration change rather than an ad-hoc package install. Without the module each image would grow its own list and drift.",
      cites := ["nix", "nixos"] },
    { kind := .lifecycle,
      body := "Declared: tools/_nixos.nix sets environment.systemPackages to git, vim, htop and proton-pass-cli using the pinned nixpkgs set. Exposed: tools/tools.nix exports flake.nixosModules.tools pointing at _nixos.nix, so an image opts in by importing the module, as yoga-c940 does for the live image and both workstation configurations. Built: the packages come from the flake-locked nixpkgs and are substituted or built as part of the system closure; there is no crate or wrapper of this module's own. Run: the binaries are on PATH in the user's shell and on the console. Changed: adding or removing a tool is one line in the package list, reviewed and rebuilt into the images that import it. Retired: removing an import drops the tools from that image; removing the module deletes the export and any image import must be updated. No service, timer or account is created.",
      cites := ["nix", "nixos"] },
    { kind := .pipeline,
      body := "Every push evaluates the flake and the module's registry entry, library row and paper; the repo-wide gates checks.languages, checks.languages-ratchet, checks.paths, checks.paths-scan, checks.papers and checks.plan hold the tree to its language rule, declared paths, paper baseline and plan coherence. There is no module-specific check, crate test or perf target: the module is four package names, so the check surface is the evaluation itself and the image builds that import it. The desktop VM test in modules/desktop imports this module alongside welcome and tmux and verifies that pass-cli runs in the booted image, which exercises the credential client indirectly. Images that import the module carry the tools in their system closure, and the shared binary cache means unchanged packages are substituted rather than rebuilt. The module deploys nowhere by itself; it is part of every image whose module list names it.",
      cites := ["nixos", "nix"] },
    { kind := .agents,
      body := "upkeep owns the base tools list: it is the team that keeps the repository's tools pinned and building, and its charter measures that pinned projects stay current within a month of release. review holds the list and its checks because an unnecessary package enlarges every image closure and a missing one blocks first use. security reviews proton-pass-cli in particular because it is the client that talks to the owner's Proton Pass account and prints sign-in links; the module only installs the upstream binary and writes no credential or configuration of its own. No team owns an ongoing runtime lifecycle for the module: the packages update through nixpkgs pins and the flake lock, and no service, account or secret is created. The owner's sign-in remains a human step when pass-cli login is run.",
      cites := ["protonpass"] },
    { kind := .tools,
      body := "The module installs four command-line tools and nothing else. git provides version control, branch and history inspection, and the commands the harness and agents use on the repository. vim is a modal terminal editor available when a graphical editor is absent or a console is the only interface. htop shows processes, load and memory interactively on the console, useful during bring-up and when diagnosing a booted image. proton-pass-cli is the Proton Pass client: pass-cli login prints a URL that can be opened and approved on the owner's phone, and pass-cli item view reads vault items as metadata without printing secret values. None of these tools is wrapped or given elevated privileges by the module; they run with the invoking user's permissions, and the image's sudo policy comes from the image configuration, not here.",
      cites := ["git", "vim", "htop", "protonpass"] },
    { kind := .data,
      body := "The module reads no dataset and stores no data of its own. Its input is the package list and the pinned nixpkgs revision in the flake lock; its output is the closure entries for git, vim, htop and proton-pass-cli installed into environment.systemPackages. At runtime git reads whatever repository the user opens, vim reads and writes the user's files, htop reads kernel process and memory state, and pass-cli reads the user's Proton Pass session and vault metadata when invoked. The module itself declares no configuration file, no environment variable, no cache path and no persistent state; the Proton Pass session belongs to the proton module's declared profiles and the credential graph. There is no cadence: packages move when the flake lock is updated. Licences are those of the upstream packages as shipped by nixpkgs.",
      cites := ["nix", "nixos"] },
    { kind := .design,
      body := "The design is deliberately the smallest NixOS module in the repository: one file sets environment.systemPackages with four packages under with pkgs, and one file exports it as flake.nixosModules.tools. The split follows the repository's template shape of a top-level declaration file, a _nixos.nix implementation, a library row and a registry entry, so the module contract can see it. Using NixOS's module system means images compose the list through ordinary imports and package overrides, and the flake lock pins the exact nixpkgs revision for every tool. The module does not define options because there is nothing to tune per image yet; an image that needs a different set can add packages beside the import. The comment in _nixos.nix calls the list shared by the desktop image while the registry title says every image, which reflects how it is currently imported rather than a typed guarantee.",
      cites := ["nix", "nixos"] },
    { kind := .guarantees,
      body := "The module has no Lean theorems and declares no perf target, so its guarantees are structural rather than kernel-checked. Nix evaluation guarantees the package names exist in the pinned nixpkgs and that the module exports a valid NixOS module; the flake lock guarantees the same package derivations are used on every evaluation. Any image that imports flake.nixosModules.tools gets the four binaries in its system closure, so a missing tool is a build-time evaluation error rather than a late runtime surprise. The desktop VM test in modules/desktop boots an image that imports the module and runs pass-cli --version, which confirms the credential client is present and executable. The module does not prove properties about the tools' behaviour, does not pin each tool's version separately from nixpkgs, and has no check that every image imports it; those are recorded as gaps.",
      cites := ["nixos"] },
    { kind := .performance,
      body := "No perf target is declared for the module. Its build cost is the closure size of four packages and their dependencies in the image; git, vim and htop are already common in NixOS systems and come from the shared binary cache, so the marginal build cost is near zero when the cache is warm. proton-pass-cli adds its own runtime closure and the configuration it reads when the user logs in. Because the tools are part of each image's system closure, they affect image size and substitution time, which is why the list is kept to four packages and why review checks additions. The module adds no build steps, no wrappers and no tests of its own, so its evaluation and check time is negligible compared with crate builds. There is no measurement method to move because there is no declared number.",
      cites := ["nixos"] },
    { kind := .priorWork,
      body := "The module is an ordinary application of the NixOS module system and the pinned nixpkgs package set, following the declaration model described in Dolstra's purely functional deployment thesis. Each tool is upstream software used unchanged: git and its Pro Git reference for version control, Vim's documentation for the editor, htop for interactive process viewing, and Proton Pass for credential sign-in from the console. The choice to keep the base minimal echoes the repository's language and image-size rules elsewhere, where packages are added to a specific image only when a check or a workflow needs them. The module's placement as a registry entry and a shell library row follows the repository's module template, the same pattern every other module uses.",
      cites := ["nix", "nixos", "git", "vim", "htop", "protonpass"] },
    { kind := .gaps,
      body := "Three gaps are visible. First, the module has no Lean rule and no module-specific check: nothing proves that every image meant to carry the tools actually imports the module, and the registry title saying every image overstates the current wiring, since the installer image does not import it. Second, the comment in _nixos.nix calls the list shared by the desktop image while the module is imported by the Yoga live image and workstation configurations as well; the intent should be stated once and checked. Third, package versions move only with the flake lock, with no per-tool currency check or advisory watch in this module, although upkeep's charter measures pinned projects staying current. Closing these means adding a small check that named images include the tools, tightening the comment and title, and deciding whether a tool needs its own pin outside nixpkgs. No service or data migration is involved.",
      cites := ["nixos"] }
  ],
  citations := [
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "nixos", title := "NixOS Manual", authors := ["NixOS contributors"], year := 2026, source := .url "https://nixos.org/manual/nixos/stable/" },
    { key := "git", title := "Pro Git", authors := ["Scott Chacon", "Ben Straub"], year := 2014, source := .url "https://git-scm.com/book/en/v2" },
    { key := "vim", title := "Vim documentation", authors := ["Bram Moolenaar", "Vim contributors"], year := 2026, source := .url "https://www.vim.org/docs.php" },
    { key := "htop", title := "htop", authors := ["Hisham Muhammad", "htop contributors"], year := 2026, source := .url "https://htop.dev/" },
    { key := "protonpass", title := "Proton Pass", authors := ["Proton AG"], year := 2026, source := .url "https://proton.me/pass" }
  ],
  theorems := [],
  perf := [],
  checks := ["papers", "languages", "languages-ratchet", "paths", "paths-scan", "plan", "module-contract"],
  packages := [],
  agents := ["upkeep", "review", "security"]
}
