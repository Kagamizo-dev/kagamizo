# The dji-import module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.dji-import = {
    kind = "app";
    title = "The DJI drone card as a declared import: selected files, a SHA-256 manifest, and verified copies on the Desktop, Proton Drive and R2";
  };
}
