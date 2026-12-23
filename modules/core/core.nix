# Flake-wide plumbing and the module registry. Tools and checks run on
# x86_64-linux (CI and cloud sessions); the Pi images are aarch64 and
# declared in ../rpi5.
#
# Every module declares itself once, in its own meta.nix:
#
#   module.entries.<name> = { title; kind; team?; };
#
# The entry is the base type every module inherits (a template in
# ../_template); checks.module-contract holds each module directory to it,
# and no other file may declare a module's identity.
{ inputs, lib, ... }:
let
  inherit (lib) mkOption types;
in
{
  options.module.entries = mkOption {
    type = types.attrsOf (
      types.submodule {
        options = {
          title = mkOption {
            type = types.str;
            description = "One line: what this module is, as the shell and the plan show it.";
          };
          kind = mkOption {
            type = types.enum [
              "app"
              "provider"
              "tool"
              "framework"
            ];
            default = "app";
            description = "app: a user-facing app or device; provider: an account or service inside an app; tool: a CLI or library; framework: shared plumbing and enforcement.";
          };
          team = mkOption {
            type = types.nullOr types.str;
            default = null;
            description = "The chartered team that owns it, when one is declared.";
          };
        };
      }
    );
    default = { };
    description = "The typed identity of every module, declared by the module itself (modules/<m>/meta.nix).";
  };

  config = {
    systems = [ "x86_64-linux" ];

    perSystem =
      { system, pkgs, ... }:
      {
        _module.args.pkgs = import inputs.nixpkgs { inherit system; };
        formatter = pkgs.nixfmt;
      };
  };
}
