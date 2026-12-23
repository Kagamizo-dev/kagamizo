# The ratchet that keeps filesystem paths typed (modules/paths): no file
# outside the declarations may introduce a raw absolute-path literal or read
# one of the path variables, and the backlog of files that still do may only
# shrink.
#
#   repo.paths.baseline        path -> how many raw path literals and path
#                              variable reads it holds today (generated with
#                              `nix run .#lang-scan -- paths-baseline .`)
#
#   checks.paths-scan   lang-scan over the tree: a file not in the baseline
#                       with a raw path literal or a path variable read fails,
#                       a file above its baseline count fails, and a file
#                       below it is stale (lower the baseline); the same check
#                       runs in the pre-commit hook through `lang-scan check`
{
  lib,
  config,
  self,
  ...
}:
let
  policy = {
    # Every absolute prefix a declared path can start with.
    roots = [
      "/home"
      "/root"
      "/tmp"
      "/run"
      "/var"
      "/etc"
      "/nix"
      "/dev"
      "/proc"
      "/sys"
      "/boot"
      "/srv"
    ];
    # The closed set of variables that may carry a path (modules/paths).
    env = config.paths.envVars;
    # The files allowed to hold the raw prefixes: the model itself.
    sources = [
      "modules/paths/paths.nix"
      "modules/paths/_lean/Paths.lean"
      "modules/repo/paths.nix"
    ];
    counts = config.repo.paths.baseline;
  };
in
{
  options.repo.paths.baseline = lib.mkOption {
    type = lib.types.attrsOf lib.types.ints.unsigned;
    default = {
      "modules/agents/_runner/src/main.rs" = 4;
      "modules/agents/bridge.nix" = 1;
      "modules/agents/rooms.nix" = 1;
      "modules/android/_host.nix" = 3;
      "modules/hetzner/_agents.nix" = 4;
      "modules/hetzner/_bridge.nix" = 4;
      "modules/hetzner/_chat.nix" = 1;
      "modules/hetzner/_github-app.nix" = 1;
      "modules/hetzner/_harness.nix" = 6;
      "modules/hetzner/_runner-host.nix" = 7;
      "modules/hetzner/host.nix" = 7;
      "modules/media-edit/_src/src/lib.rs" = 3;
      "modules/media-gen/_src/src/lib.rs" = 1;
      "modules/media-gen/_src/src/player.rs" = 1;
      "modules/media-pipeline/_src/src/lib.rs" = 1;
      "modules/media-stream/_src/src/lib.rs" = 2;
      "modules/media/_host.nix" = 1;
      "modules/media/default.nix" = 4;
      "modules/migration/_host.nix" = 2;
      "modules/money/_host.nix" = 1;
      "modules/money/_ledger.nix" = 1;
      "modules/repo/_languages/src/main.rs" = 3;
      "modules/rpi5/_ephemeral.nix" = 7;
      "modules/rpi5/rpi5.nix" = 1;
      "modules/shell/shell.nix" = 1;
      "modules/tmux/_harness/src/main.rs" = 2;
      "modules/trading/_paper-host.nix" = 3;
      "modules/trading/paper.nix" = 1;
      "modules/yoga-c940/_install/src/lib.rs" = 23;
      "modules/yoga-c940/_install/src/main.rs" = 4;
      "modules/yoga-c940/_stick.nix" = 3;
      "modules/yoga-c940/_workstation.nix" = 1;
      "modules/yoga-c940/yoga-c940.nix" = 2;
    };
    description = "path -> how many raw path literals and path variable reads a file holds today; the backlog may only shrink";
  };

  config.perSystem =
    { pkgs, config, ... }:
    {
      packages.paths-policy = pkgs.writeText "paths-policy.json" (builtins.toJSON policy);

      # The builder is lang-scan itself: no shell, and its exit status is the
      # check (it writes $out only when the tree holds).
      checks.paths-scan = derivation {
        name = "paths-scan";
        inherit (pkgs.stdenv.hostPlatform) system;
        builder = lib.getExe config.packages.lang-scan;
        args = [
          "paths"
          self
        ];
      };
    };
}
