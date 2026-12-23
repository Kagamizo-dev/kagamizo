/-
The rpi5 module's paper: the Raspberry Pi 5 SD card images, ephemeral by
default and persistent as a fallback, that run the kit's machine, the tmux
agent harness and the shell served to the phone.
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "rpi5",
  title := "The Raspberry Pi 5 as the kit's appliance: an amnesic RAM-root SD image, a persistent fallback, and the tmux console",
  abstract := "The Raspberry Pi 5 is the kit's machine: a small, always-on box that runs the tmux agent harness and serves the Kagamizo shell to the owner's phone. This module builds two NixOS SD card images from nixos-raspberrypi, one ephemeral by default whose root is a RAM tmpfs over a read-only store on the card so powering off is a clean slate, and one persistent fallback with a normal writable root, both auto-logging into tmux on the console with no SSH and no passwords.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "The kit needs one machine that is cheap, quiet and disposable enough to carry, yet carries the same tmux harness, shell, reverse-engineering tools and scanners as every other image. A Raspberry Pi 5 fits the power and cost envelope, and its SD card is the only writable disk. Writing a normal root to that card means every session leaves traces and a lost card means a lost machine. The module therefore makes the default image amnesic: the whole root lives in RAM, the card is mounted read-only only as the source of the Nix store, and an overlay puts anything created at run time into a one-gigabyte RAM layer, so powering off restores the exact declared state. A persistent image remains as an explicit fallback when an experiment needs to survive a reboot.",
      cites := ["nix", "nixos"] },
    { kind := .lifecycle,
      body := "Declared: rpi5.nix defines two nixosConfigurations through nvmd's nixos-raspberrypi library, both importing the sd-image and raspberry-pi-5.base modules, the shared _nixos.nix, the tmux NixOS module, the shell runtime module for rpi5, the rea workbench module, the security tools module and the kit serve module; the ephemeral configuration additionally imports _ephemeral.nix. Built: nix build .#image and .#image-persistent produce aarch64 SD card images through system.build.sdImage. Run: flashing the image to a card and booting the Pi yields a console auto-login for user pi on tty1 that execs tmux new-session -A -s main, with NetworkManager and nmtui for Wi-Fi. Changed: the image is changed only by editing the Nix declarations and rebuilding. Retired: deleting the module removes the configurations and both image outputs; nothing on the card is state worth migrating.",
      cites := ["nix", "rpi"] },
    { kind := .pipeline,
      body := "Every push evaluates checks.ephemeral-root, which asserts over the rendered rpi5 configuration that the root filesystem is tmpfs and that the read-only store source carries the ro mount option, then produces a trivial derivation. The image builds are aarch64-linux packages and are not rebuilt by the default x86_64 checks unless asked for. The module is held by the repository-wide checks: languages and languages-ratchet keep the tree in Nix, Rust and Lean; paths and paths-scan hold declared run-state paths; papers holds the paper backlog; and module-contract checks the meta.nix entry and library.nix row. The flake outputs the two images under packages.aarch64-linux, so deployment is a manual flash on the owner's machine rather than a CI push.",
      cites := ["nix", "nixos"] },
    { kind := .agents,
      body := "upkeep owns the module: the image definitions, the ephemeral layout, the console configuration and the plan items. twin reviews it because the Pi is a physical twin of the desktop and its shell-serving role links to the phone twin; the kit serve import is the bridge. security reviews the network posture: there is no SSH listener, the only login is the tty1 auto-login for pi, sudo needs no password because the image has no stored secrets, and Wi-Fi is joined from the console through NetworkManager or the setup wizard. review holds the image outputs and the ephemeral-root assertion. The two open plan items, box64 or FEX and the Pi serving test, are blocked on hardware and are tracked in modules/plan, not solved in code yet.",
      cites := ["nixos", "tmux"] },
    { kind := .tools,
      body := "The image exposes the tmux harness as its primary interface: prefix Ctrl-a, a status bar with the project tracker and Proton Pass and Pi indicators, popups for auth and plan, the agent action palette, the fuzzy which-key finder, and the media studio preset inherited from the tmux module. The console shell is bash with a login init that attaches to tmux only on tty1 and only outside an existing TMUX session. NetworkManager and nmtui join Wi-Fi; git, vim, htop and proton-pass-cli are installed for the owner, with pass-cli login printing a URL that can be opened on a phone. The kit serve module serves the architecture-free web build of the shell and its reverse-engineering and security command-line tools, so the phone can drive the same workbench the desktop uses.",
      cites := ["tmux", "rpi"] },
    { kind := .data,
      body := "There is almost no persistent data by design. The root filesystem is a tmpfs sized at seventy-five percent of RAM; the card's ext4 root partition is mounted read-only at /nix/.ro-root with the label NIXOS_SD and noatime; a one-gigabyte tmpfs at /nix/.rw-store holds the upper and work directories of an overlay mounted at /nix/store, so the store appears writable while every change disappears at shutdown. Journald is volatile, so logs live only in RAM. The card itself carries only the NixOS store closure and the read-only image, no user files, no credentials and no passwords. The persistent fallback image is an ordinary writable ext4 root on the same card layout when a state must survive reboot, and sdImage.expandOnBoot is disabled for the ephemeral layout.",
      cites := ["nixos", "nix"] },
    { kind := .design,
      body := "The design is a small NixOS composition rather than a custom image builder. mkPi takes extra modules and calls inputs.nixos-raspberrypi.lib.nixosSystem with the nvmd sd-image and raspberry-pi-5.base modules; every shared capability is imported as the repository's own modules, so the Pi image cannot drift from the desktop image in tools or harness. _nixos.nix sets the hostname rpi5, UTC time, a normal user pi in wheel and networkmanager, passwordless sudo, getty autologin and the tty1 tmux hook, and disables remote login entirely. _ephemeral.nix overrides fileSystems with lib.mkForce for the RAM root and defines the read-only lower store and the RAM-backed overlay upper layer. The split keeps the normal boot path intact and makes the amnesic behavior a single import that can be inspected and asserted.",
      cites := ["nix", "rpi", "nixos"] },
    { kind := .guarantees,
      body := "The module states no Lean theorems of its own; its guarantee is the Nix evaluation assertion in checks.ephemeral-root. That check reads the evaluated fileSystems of the rpi5 configuration and asserts that the root entry has fsType tmpfs and that the options of /nix/.ro-root contain ro. Because Nix evaluation fails the build if an assertion is false, a change that accidentally gives the root a writable partition or drops the read-only mount of the card cannot pass the check. The repository-wide checks add the remaining structural guarantees: the module contract requires the registry entry and the library row, the paths checks hold declared paths, and the language ratchet holds the source types. The runtime consequence, that nothing survives power-off, follows from tmpfs and the overlay upper directory both living in RAM.",
      cites := ["nix", "nixos"] },
    { kind := .performance,
      body := "No perf target is declared for this module. The meaningful costs are the size of the aarch64 SD image closure and the RAM available after the tmpfs root takes seventy-five percent of memory and the store overlay takes up to one gigabyte. Boot time is dominated by reading the store closure from the SD card and starting the tmux session; once booted, the console and tmux are local and responsive, and the kit serve worker is a small HTTP server for architecture-free files. On the persistent fallback, writes go to the card and are limited by SD throughput. The ephemeral-root check is a pure evaluation and costs no build time beyond evaluating the configuration. The plan item about box64 or FEX notes the kernel page-size check before emulation performance can even be measured on the Pi.",
      cites := ["nixos", "rpi"] },
    { kind := .priorWork,
      body := "The module follows the NixOS live image pattern, where a read-only store on removable media is combined with a tmpfs root and an overlay for runtime writes, as documented in the NixOS manual and enabled by the nvmd nixos-raspberrypi flake's sd-image module for the Raspberry Pi 5. Dolstra's purely functional deployment model is the reason the image is a pure function of declarations and why changing a package rebuilds a new immutable store closure rather than patching a card in place. The tmux harness and its console-first workflow come from the repository's own tmux module, and the appliance choice of no SSH and console auto-login mirrors how the other images expose the owner's session. The two deferred items, x86 emulation through box64 or FEX and serving the shell to the phone, are named in plan.nix rather than implemented here.",
      cites := ["nix", "nixos", "rpi", "tmux"] },
    { kind := .gaps,
      body := "Three gaps remain. First, x86_64 programs on the Pi need an emulation layer, either box64 or FEX, and the plan item is blocked on hardware because the kernel page size must be checked first; until then the Pi cannot run x86-only workbench tools directly. Second, serving the shell to the phone over the local network, tether or hotspot has not been tested on the Pi, so the kit serve path is declared but unproven on this hardware. Third, the image has no CI build on aarch64, so a change that breaks the Pi configuration is caught only by the ephemeral-root assertion during evaluation and by a manual rebuild. The persistent image is a manual fallback with no automated test. Each gap is tracked in modules/rpi5/plan.nix or the repository plan, and none changes the amnesic default.",
      cites := ["nix", "rpi"] }
  ],
  citations := [
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "nixos", title := "NixOS Manual", authors := ["NixOS contributors"], year := 2026, source := .url "https://nixos.org/manual/nixos/stable/" },
    { key := "rpi", title := "nixos-raspberrypi", authors := ["nvmd"], year := 2026, source := .url "https://github.com/nvmd/nixos-raspberrypi" },
    { key := "tmux", title := "tmux wiki", authors := ["tmux contributors"], year := 2026, source := .url "https://github.com/tmux/tmux/wiki" }
  ],
  theorems := [],
  perf := [],
  checks := ["languages", "languages-ratchet", "paths", "paths-scan", "papers", "module-contract"],
  packages := [],
  agents := ["upkeep", "twin", "security", "review"]
}
