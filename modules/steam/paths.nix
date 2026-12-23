# The Steam profile's filesystem paths, declared (modules/paths): nothing the
# launcher or the guest session touches is a literal or an environment
# variable read at run time.
{ ... }:
{
  paths.runState = {
    steam-home = {
      root = "home";
      segments = [ ];
      kind = "mount";
      why = "the guest's /home, mounted from the host image in the VM variant";
    };
    steam-home-image = {
      root = "home";
      segments = [
        "user"
        ".local"
        "state"
        "kagamizo"
        "steam-profile"
        "home.img"
      ];
      kind = "file";
      why = "the sparse ext4 image holding Steam's data directory across boots";
    };
    steam-state = {
      root = "home";
      segments = [
        "user"
        ".local"
        "state"
        "kagamizo"
        "steam-profile"
      ];
      kind = "dir";
      why = "the host state directory the launcher creates";
    };
    steam-home-device = {
      root = "dev";
      segments = [
        "disk"
        "by-id"
        "virtio-steam-home"
      ];
      kind = "device";
      why = "the virtio block device QEMU attaches the home image as";
    };
    steam-guest-login = {
      root = "run";
      segments = [ "steam-login" ];
      kind = "dir";
      why = "the guest's tmpfs directory holding the login until the session reads it";
    };
    steam-guest-shared = {
      root = "tmp";
      segments = [ "shared" ];
      kind = "dir";
      why = "the 9p share QEMU mounts at /tmp/shared";
    };
    steam-guest-xchg = {
      root = "tmp";
      segments = [ "xchg" ];
      kind = "dir";
      why = "the 9p exchange directory QEMU mounts at /tmp/xchg";
    };
    steam-work = {
      root = "tmp";
      segments = [ "steam-profile-vm" ];
      kind = "dir";
      why = "the launcher's temporary working directory (shares, serial log, credential files)";
    };
  };
}
