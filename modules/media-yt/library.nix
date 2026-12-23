# modules/media-yt in the shell's library (../shell): a card on the media
# shelf, beside the clip catalog, timeline editor and generative tools.
{
  shell.apps."media-yt" = {
    name = "YouTube provider";
    category = "media";
    kind = "module";
    module = "media-yt";
    description = "YouTube as a typed source through yt-dlp: info, formats, download and direct stream URLs";
  };
}
