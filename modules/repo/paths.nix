# The ratchet that keeps filesystem paths typed (modules/paths): no file
# outside the declarations may introduce a raw absolute-path literal or read
# one of the path variables, and the backlog of files that still do may only
# shrink.
#
#   _json/path-baseline.json   path -> how many raw path literals and path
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
  baseline = lib.importJSON ./_json/path-baseline.json;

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
      "modules/repo/_json/path-baseline.json"
    ];
    inherit (baseline) counts;
  };
in
{
  perSystem =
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
