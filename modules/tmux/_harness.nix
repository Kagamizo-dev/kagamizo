# The Rust tmux harness (modules/tmux): status bar, project tracker popup,
# Proton Pass popup, Pi auth/agent wrapper, agent action palette, live
# shortcuts, and fuzzy which-key finder. The tmux, fzf, pass-cli and pi
# paths are fixed at build time so the harness always runs the pinned store
# binaries, not whatever happens to be on PATH.
#
# `extraPath` prepends packages to the harness binaries' PATH; the standalone
# session (`nix run .#tmux`) passes the media tools so the media studio's
# panes can run media-yt, media-audio and the rest directly.
{
  pkgs,
  conf ? null,
  mainProgram ? "tmux-harness",
  extraPath ? [ ],
}:
let
  pi = import ./_pi.nix { inherit pkgs; };
in
pkgs.rustPlatform.buildRustPackage (
  {
    pname = if mainProgram == "tmux-session" then "tmux-session" else "tmux-harness";
    version = "0.1.0";
    src = ./_harness;
    cargoLock.lockFile = ./_harness/Cargo.lock;
    nativeBuildInputs = pkgs.lib.optionals (extraPath != [ ]) [ pkgs.makeWrapper ];
    HARNESS_TMUX = pkgs.lib.getExe pkgs.tmux;
    HARNESS_FZF = pkgs.lib.getExe pkgs.fzf;
    HARNESS_PI_BIN = pkgs.lib.getExe pi;
    HARNESS_PASS_CLI = pkgs.lib.getExe pkgs.proton-pass-cli;
    HARNESS_PI_PROVIDER = "openrouter";
    HARNESS_PI_MODEL = "deepseek/deepseek-v4.1-flash-1214";
    doCheck = true;
    meta.mainProgram = mainProgram;
  }
  // pkgs.lib.optionalAttrs (conf != null) { HARNESS_TMUX_CONF = "${conf}"; }
  // pkgs.lib.optionalAttrs (extraPath != [ ]) {
    postInstall = ''
      for b in $out/bin/*; do
        wrapProgram "$b" --prefix PATH : ${pkgs.lib.makeBinPath extraPath}
      done
    '';
  }
)
