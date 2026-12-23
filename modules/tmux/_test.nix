# NixOS VM test: boots a machine with modules/tmux/_nixos.nix, then
#  1. checks the generated config (prefix, documented bindings), and
#  2. attaches a real tmux client on the console, presses the prefix + ?,
#     and reads the fuzzy key finder off the screen with OCR.
{
  name = "tmux-config";
  enableOCR = true;

  nodes.machine = {
    imports = [ ./_nixos.nix ];
    users.users.alice.isNormalUser = true;
    services.getty.autologinUser = "alice";
  };

  testScript = ''
    machine.wait_for_unit("multi-user.target")

    with subtest("config is loaded with a Ctrl-a prefix and documented keys"):
        # One shell, one long-lived session: no window for the server to exit
        # between separate `su` invocations.
        out = machine.succeed(
            "su - alice -c '"
            "tmux new-session -d -s probe \"sleep 600\" && "
            "tmux show -g prefix && "
            "tmux show -g extended-keys && "
            "tmux show -g extended-keys-format && "
            "tmux show -g status-right && "
            "tmux list-keys -N -T prefix; "
            "tmux kill-server'"
        )
        assert "prefix C-a" in out, f"prefix is not C-a: {out[:200]}"
        assert "extended-keys on" in out, f"extended keys are off: {out[:200]}"
        assert "extended-keys-format csi-u" in out, f"extended-key format is not csi-u: {out[:200]}"
        assert "tmux-harness status" in out, "status bar does not call tmux-harness"
        for wanted in [
            "Which-key: search every binding",
            "Which-key menu",
            "New Pi agent window",
            "Proton Pass status / login",
            "Pi auth status",
            "Project tracker",
            "Agent action palette",
            "Split side-by-side",
            "Reload tmux config",
            "Media studio: 4-pane ingest/analyze/stems/edit workspace",
        ]:
            assert wanted in out, f"missing binding: {wanted}"

    with subtest("harness status line names project tracker and auth"):
        out = machine.succeed("su - alice -c 'tmux-harness status'")
        assert "Proton Pass" in out, out
        assert "Pi" in out, out

    with subtest("prefix + ? opens the fuzzy key finder"):
        machine.wait_until_tty_matches("1", "alice@machine")
        machine.send_chars("tmux\n")
        machine.sleep(3)
        machine.send_key("ctrl-a")
        machine.send_chars("?")
        machine.wait_for_text("filter")
        machine.screenshot("key-finder")
  '';
}
