# The tmux harness config, shared by the NixOS module (`/etc/tmux.conf`) and
# the standalone `nix run .#tmux` session. `harness` is the tmux-harness package
# whose absolute path is baked into the bindings and status bar.
{ pkgs, harness }:
let
  # The media studio window: a tiled four-pane workspace whose panes are
  # named for the workflow, opened with prefix m or from the Space menu.
  # `mediaCmds` is the form a display-menu command uses (literal `;`),
  # `mediaBind` the form a bind uses (escaped `\;`).
  mediaPanes = [
    "split-window -h -c '#{pane_current_path}'"
    "split-window -v -c '#{pane_current_path}'"
    "split-window -v -c '#{pane_current_path}'"
    "select-layout tiled"
    "select-pane -t 1 -T 'ingest media-yt'"
    "select-pane -t 2 -T 'analyze media-audio'"
    "select-pane -t 3 -T 'stems media-audio'"
    "select-pane -t 4 -T 'edit media-edit'"
  ];
  mediaCmds =
    "new-window -c '#{pane_current_path}' -n media ; " + builtins.concatStringsSep " ; " mediaPanes;
  mediaBind =
    "new-window -c '#{pane_current_path}' -n media \\; " + builtins.concatStringsSep " \\; " mediaPanes;

  extraConfig = ''
    set -g mouse on
    set -g renumber-windows on
    set -g set-clipboard on
    set -g focus-events on
    set -g extended-keys on
    set -g extended-keys-format csi-u
    set -g status-interval 5
    set -g status-position bottom
    setw -g pane-base-index 1
    setw -g automatic-rename on

    # ---- soft TUI palette, matching niri/waybar ----
    set -g pane-border-style "fg=colour238"
    set -g pane-active-border-style "fg=colour75"
    set -g message-style "bg=colour235,fg=colour250"
    set -g message-command-style "bg=colour235,fg=colour250"
    set -g mode-style "bg=colour75,fg=colour235"
    set -g status-style "bg=colour235,fg=colour250"
    set -g status-left-length 80
    set -g status-right-length 180
    # Pane titles, so the media studio's four panes name their stage.
    set -g pane-border-status top
    set -g pane-border-format " #[fg=colour117,bold]#{pane_index}#[default] #{pane_title} "
    set -g window-status-current-style "bg=colour75,fg=colour235,bold"
    set -g window-status-activity-style "fg=colour214"
    set -g window-status-bell-style "fg=colour196"
    set -g window-status-format "#I #W#{?window_zoomed_flag,+,} "
    set -g window-status-current-format "#I #W#{?window_zoomed_flag,+,} "

    # ---- status bar: session, windows, tracker/auth, clock ----
    set -g status-left "#[bold,fg=colour117] #S #[default]#{?client_prefix,#[bg=colour213 fg=colour235 bold] PREFIX #[default]#[fg=colour245]a agent · p proton · i pi · . actions · ? keys #[default],}"
    set -g status-right "#[fg=colour245]? keys · Space menu#[default]  #(${harness}/bin/tmux-harness status '#{pane_current_path}')  #[fg=colour245]%H:%M "

    # ---- which-key ----
    bind -N "Which-key: search every binding" ? display-popup -E -w 85% -h 85% -T " tmux keys " ${harness}/bin/tmux-harness keys
    bind -N "Which-key: search every binding" / display-popup -E -w 85% -h 85% -T " tmux keys " ${harness}/bin/tmux-harness keys

    bind -N "Which-key menu" Space display-menu -T "#[align=centre] tmux " -x C -y C \
      "Search every key"      "?" "display-popup -E -w 85% -h 85% -T ' tmux keys ' ${harness}/bin/tmux-harness keys" \
      "" \
      "-#[nodim,bold]Agents & auth" "" "" \
      "  New Pi agent"        "a" "new-window -c '#{pane_current_path}' -n agent '${harness}/bin/tmux-harness agent'" \
      "  Continue Pi agent"   "A" "new-window -c '#{pane_current_path}' -n agent '${harness}/bin/tmux-harness agent --continue'" \
      "  Agent actions"       "." "display-popup -E -d '#{pane_current_path}' -w 75% -h 50% -T ' Agent actions ' '${harness}/bin/tmux-harness action pick'" \
      "  Pi auth status"      "i" "display-popup -E -w 75% -h 60% -T ' Pi auth ' '${harness}/bin/tmux-harness pi-auth'" \
      "  Pi login"            "I" "display-popup -E -w 75% -h 60% -T ' Pi login ' '${harness}/bin/tmux-harness pi-login'" \
      "  Proton Pass"         "p" "display-popup -E -w 75% -h 60% -T ' Proton Pass ' '${harness}/bin/tmux-harness proton'" \
      "  Project tracker"     "g" "display-popup -E -d '#{pane_current_path}' -w 80% -h 70% -T ' Project tracker ' '${harness}/bin/tmux-harness plan'" \
      "" \
      "-#[nodim,bold]Media studio"  ""  "" \
      "  Open the 4-pane media workspace" "m" "${mediaCmds}" \
      "  Ingest a URL (media-yt)"  "" "new-window -c '#{pane_current_path}' -n media-ingest" \
      "  Analyze (media-audio)"     "" "new-window -c '#{pane_current_path}' -n media-analyze" \
      "  Stems (media-audio)"       "" "new-window -c '#{pane_current_path}' -n media-stems" \
      "  Edit (media-edit)"         "" "new-window -c '#{pane_current_path}' -n media-edit" \
      "  Stream / review (media-stream)" "" "new-window -c '#{pane_current_path}' -n media-stream" \
      "" \
      "-#[nodim,bold]Windows"  ""  "" \
      "  New window"          c   "new-window -c '#{pane_current_path}'" \
      "  Rename window"       ,   "command-prompt -I '#W' 'rename-window -- \"%%\"'" \
      "  Pick window"         w   "choose-tree -Zw" \
      "  Close window"        X   "confirm-before -p 'kill window #W? (y/n)' kill-window" \
      "" \
      "-#[nodim,bold]Panes"    ""  "" \
      "  Split right"         |   "split-window -h -c '#{pane_current_path}'" \
      "  Split down"          -   "split-window -v -c '#{pane_current_path}'" \
      "  Zoom pane"           z   "resize-pane -Z" \
      "  Close pane"          x   "confirm-before -p 'kill pane? (y/n)' kill-pane" \
      "" \
      "-#[nodim,bold]Sessions" ""  "" \
      "  Pick session"        s   "choose-tree -Zs" \
      "  New session"         S   "command-prompt -p 'new session name:' 'new-session -s \"%%\"'" \
      "  Detach"              d   "detach-client" \
      "" \
      "Reload config"         r   "source-file /etc/tmux.conf ; display 'reloaded'"

    # ---- agent & auth shortcuts ----
    bind -N "New Pi agent window"          a new-window -c "#{pane_current_path}" -n agent "${harness}/bin/tmux-harness agent"
    bind -N "Continue Pi agent window"     A new-window -c "#{pane_current_path}" -n agent "${harness}/bin/tmux-harness agent --continue"
    bind -N "Agent action palette"         . display-popup -E -d "#{pane_current_path}" -w 75% -h 50% -T " Agent actions " "${harness}/bin/tmux-harness action pick"
    bind -N "Pi auth status"               i display-popup -E -w 75% -h 60% -T " Pi auth " "${harness}/bin/tmux-harness pi-auth"
    bind -N "Pi login (OpenRouter)"        I display-popup -E -w 75% -h 60% -T " Pi login " "${harness}/bin/tmux-harness pi-login"
    bind -N "Proton Pass status / login"   p display-popup -E -w 75% -h 60% -T " Proton Pass " "${harness}/bin/tmux-harness proton"
    bind -N "Project tracker"              g display-popup -E -d "#{pane_current_path}" -w 80% -h 70% -T " Project tracker " "${harness}/bin/tmux-harness plan"

    # ---- media studio: a four-pane audio/video workspace ----
    bind -N "Media studio: 4-pane ingest/analyze/stems/edit workspace" m ${mediaBind}
    bind -N "Media: ingest a URL (media-yt)"   -n M-i new-window -c "#{pane_current_path}" -n media-ingest
    bind -N "Media: analyze (media-audio)"     -n M-a new-window -c "#{pane_current_path}" -n media-analyze
    bind -N "Media: stems (media-audio)"       -n M-s new-window -c "#{pane_current_path}" -n media-stems
    bind -N "Media: edit (media-edit)"         -n M-e new-window -c "#{pane_current_path}" -n media-edit
    bind -N "Media: stream (media-stream)"     -n M-r new-window -c "#{pane_current_path}" -n media-stream

    # ---- windows ----
    bind -N "New window (same directory)"   c new-window -c "#{pane_current_path}"
    bind -N "Next window (no prefix: Shift-Right)"     -n S-Right next-window
    bind -N "Previous window (no prefix: Shift-Left)"  -n S-Left  previous-window
    bind -N "Close window (asks first)"     X confirm-before -p "kill window #W? (y/n)" kill-window

    # ---- panes ----
    bind -N "Split side-by-side (same directory)" | split-window -h -c "#{pane_current_path}"
    bind -N "Split top/bottom (same directory)"   - split-window -v -c "#{pane_current_path}"
    bind -N "Focus pane left"  h select-pane -L
    bind -N "Focus pane down"  j select-pane -D
    bind -N "Focus pane up"    k select-pane -U
    bind -N "Focus pane right" l select-pane -R
    bind -N "Focus pane (no prefix: Alt-arrows)" -n M-Left  select-pane -L
    bind -N "Focus pane (no prefix: Alt-arrows)" -n M-Down  select-pane -D
    bind -N "Focus pane (no prefix: Alt-arrows)" -n M-Up    select-pane -U
    bind -N "Focus pane (no prefix: Alt-arrows)" -n M-Right select-pane -R
    bind -N "Resize pane left (repeatable)"  -r H resize-pane -L 5
    bind -N "Resize pane down (repeatable)"  -r J resize-pane -D 5
    bind -N "Resize pane up (repeatable)"    -r K resize-pane -U 5
    bind -N "Resize pane right (repeatable)" -r L resize-pane -R 5
    bind -N "Cycle pane layouts" = next-layout

    # ---- misc ----
    bind -N "Reload tmux config" r source-file /etc/tmux.conf \; display "tmux config reloaded"

    # ---- copy mode (vi keys) ----
    bind -N "Enter copy mode (scroll/search/select)" Enter copy-mode
    bind -T copy-mode-vi -N "Start selection" v send -X begin-selection
    bind -T copy-mode-vi -N "Toggle rectangle selection" C-v send -X rectangle-toggle
    bind -T copy-mode-vi -N "Copy selection and leave copy mode" y send -X copy-selection-and-cancel

    # Restore agent-added prefix shortcuts on a new server.
    run-shell -b "${harness}/bin/tmux-harness shortcuts load"
  '';

  # Standalone session (`nix run .#tmux`): the same settings the NixOS
  # programs.tmux module writes before extraConfig, then extraConfig itself.
  # (mediaCmds/mediaBind are defined just above.)
  fullConfig = pkgs.writeText "tmux-harness.conf" ''
    set -g default-terminal "tmux-256color"
    set -g base-index 1
    setw -g pane-base-index 1
    set -g history-limit 50000
    set -g status-keys vi
    set -g mode-keys vi
    set -s escape-time 10
    setw -g clock-mode-style 24
    set -g prefix C-a
    unbind C-b
    bind a send-prefix
    bind C-a last-window

    ${extraConfig}
  '';
in
{
  inherit extraConfig fullConfig;
}
