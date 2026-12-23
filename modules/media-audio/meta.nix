# The media-audio module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media-audio = {
    kind = "app";
    title = "Open-source audio analysis, demucs-rs stems and ffmpeg/rubberband edits, held to the source's rights";
  };
}
