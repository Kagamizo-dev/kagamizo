# Where the wrappers run, declared: nothing they see comes from outside Nix
# except what is named here, and every path is a declared run-state path
# (../paths), never a literal or a variable read. The cloud session's
# container is a host the repo does not define (its image is Anthropic's), so
# it is treated as untrusted: every wrapper starts from an empty environment
# (`env -i`, ../_lib/frozen.nix) and gets exactly the variables below.
#
#   runtime.host.home         the session's HOME (paths.runState.host-home)
#   runtime.host.passThrough  the only variables taken from the host, by
#                             name: its egress proxy and that proxy's CA
#   runtime.caller            the environment every wrapper runs with,
#                             derived from the declared paths
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.runtime;
  paths = config.paths;
in
{
  options.runtime = {
    host = {
      home = mkOption {
        type = types.strMatching "/[A-Za-z0-9._/-]*[A-Za-z0-9._-]";
        default = paths.runState.host-home.path;
        defaultText = "paths.runState.host-home.path";
        description = "The session's HOME; pass-cli's session is under its XDG data folder.";
      };
      passThrough = mkOption {
        type = types.listOf (
          types.enum [
            "HTTPS_PROXY"
            "https_proxy"
            "NO_PROXY"
            "no_proxy"
            "SSL_CERT_FILE"
            "NIX_SSL_CERT_FILE"
            "CURL_CA_BUNDLE"
            "REQUESTS_CA_BUNDLE"
            "GIT_SSL_CAINFO"
          ]
        );
        description = "Variables taken from the host by name (values are the host's): its proxy and CA.";
      };
    };
    caller = mkOption {
      type = types.attrsOf types.str;
      readOnly = true;
      description = "Every declared variable a wrapper runs with, but PATH (the wrapper's own closure).";
    };
  };

  config.runtime = {
    host = {
      passThrough = [
        "HTTPS_PROXY"
        "https_proxy"
        "NO_PROXY"
        "no_proxy"
        "SSL_CERT_FILE"
        "NIX_SSL_CERT_FILE"
        "CURL_CA_BUNDLE"
        "REQUESTS_CA_BUNDLE"
        "GIT_SSL_CAINFO"
      ];
    };
    caller = {
      HOME = cfg.host.home;
      XDG_CONFIG_HOME = paths.env.xdg-config.path;
      XDG_DATA_HOME = paths.env.xdg-data.path;
      XDG_CACHE_HOME = paths.env.xdg-cache.path;
      XDG_STATE_HOME = paths.env.xdg-state.path;
      # The kernel keyring is not there in a container; the key is a file
      # in the (ephemeral) home.
      PROTON_PASS_KEY_PROVIDER = "fs";
      LANG = "C.UTF-8";
      # Private working folders (mktemp) go here, never a default.
      TMPDIR = paths.runState.tmp.path;
    };
  };
}
