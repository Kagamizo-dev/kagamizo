# Proton Drive as data: the declared folder tree. The account's real tree is
# kept by hand with rclone's protondrive remote (whose session lives in Proton
# Pass as `rclone-proton-drive-config`); this records what the tree should be,
# so drift is visible and a later `drive plan` can report it.
#
#   protonDrive.folders   the declared folder paths, slash-separated
{
  lib,
  config,
  ...
}:
let
  inherit (lib) mkOption types;
in
{
  options.protonDrive = {
    account = mkOption {
      type = types.str;
      description = "The Proton account whose Drive this is.";
    };
    configItem = mkOption {
      type = types.str;
      description = "Proton Pass item holding the rclone protondrive config.";
    };
    folders = mkOption {
      type = types.listOf (types.strMatching "[A-Za-z0-9][A-Za-z0-9 /_-]*");
      default = [ ];
      description = "Declared folder paths, slash-separated, parents before children.";
    };
  };

  config.protonDrive = {
    account = "zach@mirazo.org";
    configItem = "rclone-proton-drive-config";
    folders = [
      "Inbox"
      "Identity"
      "Identity/ID"
      "Travel"
      "Documents"
      "Documents/Legal"
      "Media"
      "Media/Photos"
      "Media/Videos"
      "Media/Videos/DJI"
      "Media/Videos/DJI/2026-11"
      "Media/Audio"
      "Backups"
      "Archive"
    ];
  };
}
