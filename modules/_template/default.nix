# The golden module template: every module is its own independent pipeline
# (own plan.nix, own backlog, own checks, own Lean rule, own Rust/Nix code)
# and shares only the typed base from modules/core (module.entries, via
# meta.nix) and the repo-wide gates (languages, paths, papers, contract).
#
# Files a complete module has:
#   meta.nix            the typed identity (module.entries.<name>)
#   library.nix         the shell registration
#   default.nix         options, packages, checks (this file)
#   _lean/<Name>.lean   the Lean rule and its theorems (if it has rules)
#   _lean/Paper.lean    the paper (11 sections, cites its own theorems)
#   _src/               a Rust crate when there is code (with tests)
#   plan.nix            its plan.items / plan.decisions
#   backlog.nix         its agents.backlog entries, briefs in _backlog/
# See modules/dji-import for the worked example.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.example;
in
{
  options.example = {
    message = mkOption {
      type = types.str;
      default = "hello";
      description = "Whatever the module declares; typed, never a free-form bag.";
    };
  };

  config.perSystem =
    { pkgs, config, ... }:
    let
      crate = pkgs.rustPlatform.buildRustPackage {
        pname = "example";
        version = "0.1.0";
        src = ./_src;
        cargoLock.lockFile = ./_src/Cargo.lock;
        # The declaration baked in as a compile-time constant, so the
        # binary and the Nix module cannot disagree.
        EXAMPLE_MESSAGE = cfg.message;
        nativeBuildInputs = [ pkgs.makeWrapper ];
        postInstall = ''
          wrapProgram $out/bin/example --prefix PATH : ${
            lib.makeBinPath [
              config.packages.pass-cli
              config.packages.secretspec
            ]
          }
        '';
        doCheck = false;
        meta.mainProgram = "example";
      };
    in
    {
      packages.example = crate;

      # The crate's own tests (cargo test), the way dji-import and media-yt do.
      checks.example = (
        crate.overrideAttrs (_: {
          pname = "example-tests";
          doCheck = true;
        })
      );

      # The Lean rule and the rendered facts. No shell: kagamizo.leanCheck
      # joins the file with the facts and runs Lean.
      checks.example-rules = config.kagamizo.leanCheck {
        name = "example-rules";
        source = ./_lean/Example.lean;
        facts = ''
          open Kagamizo.Example
          def declaredMessage : String := ${builtins.toJSON cfg.message}
          example : declaredMessage.length > 0 := by native_decide
        '';
      };
    };
}
