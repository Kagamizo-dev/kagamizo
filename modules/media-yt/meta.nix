# The media-yt module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media-yt = {
    kind = "app";
    title = "YouTube as a typed source: a declared-host gate, a rights-typed media pool, and yt-dlp as a pinned subprocess";
  };
}
