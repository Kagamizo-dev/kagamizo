# tmux as the personal agent user space on every image: Ctrl-a prefix, a
# status bar with the project tracker and Proton Pass / Pi auth indicators,
# popups for login and the plan, agent action palette, live shortcuts,
# which-key menu and fuzzy key finder, plus Pi's extended-key support.
# Config lives in ./_config.nix so `nix run .#tmux` starts the same harness
# on a separate tmux server.
{ pkgs, ... }:
let
  harness = import ./_harness.nix { inherit pkgs; };
  config = import ./_config.nix { inherit pkgs harness; };
in
{
  programs.tmux = {
    enable = true;
    shortcut = "a"; # prefix = Ctrl-a (Ctrl-a Ctrl-a / Ctrl-a a sends a literal Ctrl-a)
    terminal = "tmux-256color";
    keyMode = "vi";
    escapeTime = 10;
    historyLimit = 50000;
    baseIndex = 1;
    clock24 = true;
    extraConfig = config.extraConfig;
  };

  environment.systemPackages = [
    harness
    pkgs.fzf
  ];
}
