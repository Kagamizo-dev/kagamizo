# tmux, on every image: Ctrl-a prefix, a status bar with the project tracker
# and Proton Pass / Pi auth, agent action palette, live shortcuts, and the
# fuzzy which-key finder. `nix run .#tmux` starts the same harness on a fresh
# separate tmux server.
#
# The media studio preset (prefix m, or the Space menu) opens a four-pane
# workspace named for the media workflow; the standalone session's PATH
# carries the media tools so its panes can run them directly.
{
  flake.nixosModules.tmux = ./_nixos.nix;

  perSystem =
    { pkgs, config, ... }:
    let
      pi = import ./_pi.nix { inherit pkgs; };
      mediaPackages = [
        config.packages.media-yt
        config.packages.media-audio
        config.packages.media-edit
        config.packages.media-pipeline
        config.packages.media-gen
        config.packages.media-stream
      ];
      harness = import ./_harness.nix {
        inherit pkgs;
        extraPath = mediaPackages;
      };
      tmuxConfig = import ./_config.nix { inherit harness pkgs; };
      session = import ./_harness.nix {
        inherit pkgs;
        conf = tmuxConfig.fullConfig;
        mainProgram = "tmux-session";
        extraPath = mediaPackages;
      };
    in
    {
      packages.pi-coding-agent = pi;
      packages.tmux-harness = harness;
      packages.tmux = session;

      checks.tmux = pkgs.testers.runNixOSTest ./_test.nix;
    };
}
