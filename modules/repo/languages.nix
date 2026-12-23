# The repository's languages (the owner's rule, 2026-11-05): the code we
# author is Rust, Lean or Nix. No bash, no Python, no JavaScript, no inline
# code of any language inside a Nix string; pinned upstream software we wrap
# (Minecraft's server, NautilusTrader, TradingAgents, dsh) is not ours and is
# wrapped by the least Nix that runs it.
#
# Today's code breaks the rule in many places, so it holds as a ratchet:
# every existing violation is a dated exception owned by a team, and the
# exceptions may only shrink.
#
#   repo.languages.code         rust, lean, nix: the code we write
#   repo.languages.data         file formats that are data, not code
#   repo.languages.exceptions   path -> { language; markers; owner; until;
#                               replacedBy }, from ./exceptions.nix
#
#   checks.languages          lang-scan over the tree: every file is code,
#                             data or an exception, and no Nix file carries
#                             more inline code than its exception records; the
#                             managed module index in README.md and AGENTS.md
#                             matches modules/, out/ is absent, and every raw
#                             filesystem path is declared (../repo/paths.nix)
#   checks.languages-ratchet  Lean (./_lean/Languages.lean): every exception
#                             is owned by a declared team and dated, and the
#                             exceptions and their markers never exceed the
#                             baseline (repo.languages.baseline)
#   lang-scan install-hook    the same binary as .git/hooks/pre-commit: it
#                             syncs README.md and AGENTS.md, checks the tree
#                             and staged hygiene (no out/, target/, generated
#                             files or conflict markers), then nixfmt on the
#                             staged Nix files; with commit-lint built beside
#                             it, it installs the commit-msg hook too
#
# Closing an exception: rewrite the file in Rust (or move its inline code
# into a crate), delete its entry, and lower the baseline by what it held.
{
  lib,
  config,
  self,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.repo.languages;
  # What the repository may hold, typed here in Nix (the lang-scan policy
  # is rendered from these declarations).
  static = {
    data = [
      "json"
      "toml"
      "md"
      "lock"
      "yml"
      "yaml"
      "png"
      "pdf"
      "request"
      "jsonl"
      "jsonc"
      "txt"
      "patch"
      "kdl"
    ];
    names = [
      ".gitignore"
      "LICENSE"
      "flake.lock"
      "Cargo.lock"
      ".gitattributes"
    ];
    skip = [
      ".git"
      "_pin"
      "node_modules"
      "target"
      "result"
    ];
    # Split so the policy itself does not trip the scanner it configures
    # (lang-scan counts these markers as substrings of Nix files).
    markers = [
      ("writeShell" + "Application")
      ("writeShell" + "Script")
      ("write" + "Script")
      ("writers." + "write")
      ("run" + "Command")
      ("<" + "script")
      ("<" + "style")
      ("python" + "3")
    ];
  };
  teams = lib.attrNames config.governance.agents;
  date = types.strMatching "[0-9]{4}-[0-9]{2}-[0-9]{2}";

  exception = types.submodule {
    options = {
      language = mkOption {
        type = types.enum [
          "nix-inline"
          "sh"
          "py"
          "js"
          "html"
          "css"
          "typ"
          "cedar"
          "go"
          "other"
        ];
        description = "What the file is, or nix-inline for code inside a Nix file.";
      };
      markers = mkOption {
        type = types.nullOr types.ints.positive;
        default = null;
        description = "For nix-inline: the inline-code markers the file may hold at most.";
      };
      owner = mkOption {
        type = types.enum teams;
        description = "The team that owes the rewrite.";
      };
      until = mkOption {
        type = date;
        description = "When the exception lapses.";
      };
      replacedBy = mkOption {
        type = types.str;
        description = "What replaces it: a Rust crate, a Nix builder.";
      };
    };
  };

  # The policy lang-scan is built with.
  policy = {
    code = [
      "rs"
      "lean"
      "nix"
    ];
    inherit (cfg) data;
    inherit (static) names skip markers;
    exceptions = lib.mapAttrs (_: e: { inherit (e) markers; }) cfg.exceptions;
    # Core framework paths (modules/governance/changes.nix, class `core`):
    # the pre-commit hook refuses a staged change to any of them unless
    # KAGAMIZO_OWNER_APPROVED=1 (set by the owner's approved PR), so an
    # agent cannot weaken the gates that hold every module.
    core = [
      "modules/repo/"
      "modules/core/"
      "modules/_lib/"
      "modules/governance/"
      "modules/paths/"
      "modules/operations/"
      "modules/plan/"
      "modules/shell/"
      "modules/_template/"
      "modules/agents/charters.nix"
      "modules/agents/backlog.nix"
      "AGENTS.md"
      "README.md"
      "flake.nix"
      "flake.lock"
      "secretspec.toml"
    ];
  };

  baseline = cfg.baseline;
  markerTotal = lib.foldl' (n: e: n + (if e.markers == null then 0 else e.markers)) 0 (
    lib.attrValues cfg.exceptions
  );

  q = builtins.toJSON;
  facts = ''

    namespace Kagamizo.Languages

    def teams : List String := [${lib.concatMapStringsSep ", " q teams}]

    def exceptions : List Exception := [
    ${lib.concatStringsSep ",\n" (
      lib.mapAttrsToList (
        path: e:
        "  { path := ${q path}, owner := ${q e.owner}, dated := ${
            lib.boolToString (e.until != "")
          }, markers := ${toString (if e.markers == null then 0 else e.markers)} }"
      ) cfg.exceptions
    )}
    ]

    def baseline : Baseline := { exceptions := ${toString baseline.exceptions}, markers := ${toString baseline.markers} }

    theorem exceptions_owned_and_dated : sound teams exceptions = true := by decide +kernel

    theorem backlog_never_grows : withinBaseline baseline exceptions = true := by decide +kernel

    end Kagamizo.Languages
  '';
in
{
  options.repo.languages = {
    code = mkOption {
      type = types.listOf (
        types.enum [
          "rust"
          "lean"
          "nix"
        ]
      );
      default = [
        "rust"
        "lean"
        "nix"
      ];
      readOnly = true;
      description = "The languages we author code in.";
    };
    data = mkOption {
      type = types.listOf (types.strMatching "[a-z0-9]+");
      default = static.data;
      description = "File extensions that are data, not code.";
    };
    exceptions = mkOption {
      type = types.attrsOf exception;
      default = { };
      description = "Each file that breaks the rule today, dated and owned (declared in ./exceptions.nix).";
    };
    baseline = mkOption {
      type = types.submodule {
        options = {
          exceptions = mkOption {
            type = types.ints.unsigned;
            description = "The most exception entries allowed; may only fall.";
          };
          markers = mkOption {
            type = types.ints.unsigned;
            description = "The most inline markers allowed; may only fall.";
          };
        };
      };
      default = {
        exceptions = 127;
        markers = 212;
      };
      description = "The language ratchet's baseline (typed in Nix; the JSON files are gone).";
    };
  };

  config = {
    perSystem =
      { pkgs, config, ... }:
      let
        policyFile = pkgs.writeText "language-policy.json" (builtins.toJSON policy);
        lang-scan = pkgs.rustPlatform.buildRustPackage {
          pname = "lang-scan";
          version = "0.1.0";
          src = ./_languages;
          cargoLock.lockFile = ./_languages/Cargo.lock;
          LANG_SCAN_POLICY = policyFile;
          LANG_SCAN_NIXFMT = lib.getExe pkgs.nixfmt;
          LANG_SCAN_COMMIT_LINT = lib.getExe config.packages.commit-lint;
          LANG_SCAN_PATHS = "${config.packages.paths-policy}";
          # The tmux snapshot check runs from the pre-commit hook when a
          # staged path touches modules/tmux.
          LANG_SCAN_TMUX_SNAP = lib.getExe config.packages.tmux-snap;
          doCheck = true;
          meta.mainProgram = "lang-scan";
        };
      in
      {
        packages.lang-scan = lang-scan;

        checks.languages = derivation {
          name = "languages";
          inherit (pkgs.stdenv.hostPlatform) system;
          builder = lib.getExe lang-scan;
          args = [
            "check"
            self
          ];
        };

        checks.languages-ratchet =
          assert lib.assertMsg (lib.length (lib.attrNames cfg.exceptions) <= baseline.exceptions)
            "repo.languages: ${toString (lib.length (lib.attrNames cfg.exceptions))} exceptions, the baseline allows ${toString baseline.exceptions}";
          assert lib.assertMsg (markerTotal <= baseline.markers)
            "repo.languages: ${toString markerTotal} inline markers, the baseline allows ${toString baseline.markers}";
          config.kagamizo.leanCheck {
            name = "languages-ratchet";
            source = ./_lean/Languages.lean;
            inherit facts;
          };
      };
  };
}
