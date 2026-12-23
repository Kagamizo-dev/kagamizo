# Every filesystem path the repository touches, typed: a closed set of roots,
# validated segments, and a declaration for each run-state path and for each
# environment variable that carries one.
#
#   paths.runState.<name> = { root; segments; kind; why; }
#       root     one of paths.roots (a closed enum; never a free-form string)
#       segments path components, each matching [A-Za-z0-9._+-]+ and never
#                "." or "..": a declared path cannot climb out of its root
#       kind     dir, file, socket, device or mount
#       path     (read-only) the absolute path, built from root + segments
#   paths.env.<name> = { var; target; why; }
#       var      one of paths.envVars (the closed set of variables that may
#                carry a path); target is a declared run-state path
#
# `checks.paths` renders the declarations as Lean facts and has the kernel
# decide that every path is canonical, that every path stays under its
# declared root, that every environment variable names a declared path, and
# that names are unique (./_lean/Paths.lean holds the structural theorems).
# `checks.paths-scan` (../repo/paths.nix) is the ratchet: no file outside the
# declarations may introduce a raw absolute-path literal or read one of the
# path variables, and the backlog of such reads may only shrink.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  top = config;

  # The roots a declared path may live under, as their first segments.
  roots = {
    root = [ ];
    home = [ "home" ];
    tmp = [ "tmp" ];
    run = [ "run" ];
    var = [ "var" ];
    etc = [ "etc" ];
    nix = [ "nix" ];
    dev = [ "dev" ];
    proc = [ "proc" ];
    sys = [ "sys" ];
    boot = [ "boot" ];
    srv = [ "srv" ];
  };

  # The only variables that may carry a path; reading any of them without a
  # declaration here is what `checks.paths-scan` refuses.
  envVars = [
    "HOME"
    "TMPDIR"
    "XDG_CONFIG_HOME"
    "XDG_DATA_HOME"
    "XDG_CACHE_HOME"
    "XDG_STATE_HOME"
    "XDG_RUNTIME_DIR"
  ];

  segment = types.addCheck (types.strMatching "[A-Za-z0-9._+-]+") (s: s != "." && s != "..");

  toPath = root: segments: "/" + lib.concatStringsSep "/" (roots.${root} ++ segments);

  runState = types.submodule (
    { config, ... }:
    {
      options = {
        root = mkOption {
          type = types.enum (lib.attrNames roots);
          description = "The root the path lives under.";
        };
        segments = mkOption {
          type = types.listOf segment;
          default = [ ];
          description = "Path components after the root; no empty, `.` or `..`.";
        };
        kind = mkOption {
          type = types.enum [
            "dir"
            "file"
            "socket"
            "device"
            "mount"
          ];
          description = "What the path is.";
        };
        why = mkOption {
          type = types.str;
          description = "What reads or writes it.";
        };
        path = mkOption {
          type = types.str;
          readOnly = true;
          description = "The absolute path, built from root and segments.";
        };
      };
      config.path = toPath config.root config.segments;
    }
  );

  env = types.submodule (
    { config, ... }:
    {
      options = {
        var = mkOption { type = types.enum envVars; };
        target = mkOption {
          type = types.enum (lib.attrNames top.paths.runState);
          description = "The declared run-state path this variable carries.";
        };
        why = mkOption { type = types.str; };
        path = mkOption {
          type = types.str;
          readOnly = true;
        };
      };
      config.path = top.paths.runState.${config.target}.path;
    }
  );

  cfg = top.paths;
  q = builtins.toJSON;

  decl =
    n: d: "{ name := ${q n}, root := .${d.root}, segments := ${q d.segments}, kind := ${q d.kind} }";
  bind = n: e: "{ name := ${q n}, var := ${q e.var}, target := ${q e.target} }";
in
{
  options.paths = {
    roots = mkOption {
      type = types.attrsOf (types.listOf segment);
      readOnly = true;
      description = "The closed set of roots a declared path may live under.";
    };
    envVars = mkOption {
      type = types.listOf (types.enum envVars);
      readOnly = true;
      description = "The closed set of variables that may carry a path.";
    };
    runState = mkOption {
      type = types.attrsOf runState;
      default = { };
      description = "Every filesystem path a module reads or writes.";
    };
    env = mkOption {
      type = types.attrsOf env;
      default = { };
      description = "Every environment variable that carries a declared path.";
    };
  };

  config = {
    paths = {
      inherit roots envVars;

      runState = {
        host-home = {
          root = "root";
          segments = [ "root" ];
          kind = "dir";
          why = "the session's HOME on a host the repository does not define (modules/runtime)";
        };
        session-home = {
          root = "home";
          segments = [ "user" ];
          kind = "dir";
          why = "the owner's session home in the Steam profile and on the workstation";
        };
        tmp = {
          root = "tmp";
          segments = [ ];
          kind = "dir";
          why = "TMPDIR and every temporary working directory";
        };
        kvm = {
          root = "dev";
          segments = [ "kvm" ];
          kind = "device";
          why = "hardware acceleration for the Steam profile VM";
        };
        xdg-config = {
          root = "root";
          segments = [
            "root"
            ".config"
          ];
          kind = "dir";
          why = "XDG_CONFIG_HOME under the host home";
        };
        xdg-data = {
          root = "root";
          segments = [
            "root"
            ".local"
            "share"
          ];
          kind = "dir";
          why = "XDG_DATA_HOME under the host home";
        };
        xdg-cache = {
          root = "root";
          segments = [
            "root"
            ".cache"
          ];
          kind = "dir";
          why = "XDG_CACHE_HOME under the host home";
        };
        xdg-state = {
          root = "root";
          segments = [
            "root"
            ".local"
            "state"
          ];
          kind = "dir";
          why = "XDG_STATE_HOME under the host home";
        };
      };

      env = {
        home = {
          var = "HOME";
          target = "host-home";
          why = "the wrappers' HOME (modules/runtime, _lib/frozen.nix)";
        };
        tmpdir = {
          var = "TMPDIR";
          target = "tmp";
          why = "the wrappers' temporary directory (modules/runtime)";
        };
        xdg-config = {
          var = "XDG_CONFIG_HOME";
          target = "xdg-config";
          why = "the wrappers' configuration directory";
        };
        xdg-data = {
          var = "XDG_DATA_HOME";
          target = "xdg-data";
          why = "the wrappers' data directory (pass-cli's session)";
        };
        xdg-cache = {
          var = "XDG_CACHE_HOME";
          target = "xdg-cache";
          why = "the wrappers' cache directory";
        };
        xdg-state = {
          var = "XDG_STATE_HOME";
          target = "xdg-state";
          why = "the wrappers' state directory";
        };
      };
    };

    perSystem =
      { config, ... }:
      {
        checks.paths = config.kagamizo.leanCheck {
          name = "paths";
          source = ./_lean/Paths.lean;
          facts = ''

            namespace Kagamizo.Paths

            def declared : List Decl := [
            ${lib.concatStringsSep ",\n" (lib.mapAttrsToList decl cfg.runState)}
            ]

            def bindings : List EnvBind := [
            ${lib.concatStringsSep ",\n" (lib.mapAttrsToList bind cfg.env)}
            ]

            theorem declared_canonical : declared.all Decl.canonical = true := by decide +kernel
            theorem declared_confined : declared.all Decl.confined = true := by decide +kernel
            theorem declared_named : unique (declared.map (·.name)) = true := by decide +kernel
            theorem env_bound : bindings.all (bound declared) = true := by decide +kernel

            end Kagamizo.Paths
          '';
        };
      };
  };
}
