# The tmux module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.tmux = {
    kind = "app";
    title = "the tmux agent harness: status bar, auth popups, actions and which-key";
  };
}
