# The module contract (owner's rule, 2026-12-23): every module is a
# self-contained unit, parallel-workable because it declares its own work,
# docs (Paper.lean) and checks while sharing one pipeline. This check holds
# every module to the contract:
#
#   - a typed registry entry module.entries.<name> (modules/<m>/meta.nix, the
#     base type every module inherits; see ../_template)
#   - a top-level Nix file that is not underscore-prefixed (import-tree loads it)
#   - _lean/Paper.lean (its documentation; gaps live there)
#   - library.nix (its shell library entry)
#   - a check named after the module (`<m>` or `<m>-*`)
#   - paths declared (checks.paths, checks.paths-scan) and secrets bounded
#     (checks.operations-boundary) are already repo-wide ratchets.
#
# Missing library entries and named checks are ratcheted in the typed
# repo.contract.baseline (and papers in repo.papers.baseline): they may only fall.
{ lib, config, ... }:
let
  top = config;
  dir = ../.;
  q = builtins.toJSON;
  baseline = top.repo.contract.baseline;
  paperBaseline = top.repo.papers.baseline;
  modules = lib.attrNames (
    lib.filterAttrs (n: t: t == "directory" && !lib.hasPrefix "_" n) (builtins.readDir dir)
  );
  entries = top.module.entries;
  ghosts = lib.filter (n: !(builtins.elem n modules)) (lib.attrNames entries);
in
{
  options.repo.contract.baseline = lib.mkOption {
    type = lib.types.submodule {
      options = {
        libraryMissing = lib.mkOption {
          type = lib.types.ints.unsigned;
          description = "The most modules without library.nix allowed; may only fall.";
        };
        checkMissing = lib.mkOption {
          type = lib.types.ints.unsigned;
          description = "The most modules without a named check allowed; may only fall.";
        };
      };
    };
    default = {
      libraryMissing = 5;
      checkMissing = 29;
    };
    description = "The module contract's ratchet (typed in Nix).";
  };

  config.perSystem =
    { config, ... }:
    let
      checks = lib.attrNames config.checks;
      hasCheck = m: lib.any (c: c == m || lib.hasPrefix "${m}-" c) checks;
      row =
        m:
        let
          hasNix = builtins.any (f: lib.hasSuffix ".nix" f && !lib.hasPrefix "_" f) (
            lib.attrNames (builtins.readDir (dir + "/${m}"))
          );
        in
        "{ name := ${q m}, hasEntry := ${
          lib.boolToString (entries ? ${m})
        }, hasNix := ${lib.boolToString hasNix}, hasLibrary := ${
          lib.boolToString (builtins.pathExists (dir + "/${m}/library.nix"))
        }, hasPaper := ${
          lib.boolToString (builtins.pathExists (dir + "/${m}/_lean/Paper.lean"))
        }, hasCheck := ${lib.boolToString (hasCheck m)} }";
    in
    {
      checks.module-contract = config.kagamizo.leanCheck {
        name = "module-contract";
        source = ./_lean/Contract.lean;
        facts = ''
          namespace Kagamizo.ModuleContract
          open Kagamizo.ModuleContract

          def modules : List Module := [
          ${lib.concatStringsSep ",\n" (map row modules)}
          ]

          def ghosts : List String := ${q ghosts}

          #guard noGhosts ghosts = true
          #guard contract modules ${toString baseline.libraryMissing} ${toString baseline.checkMissing} ${toString paperBaseline} = true
        '';
      };
    };
}
