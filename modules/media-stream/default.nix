# Camera/phone ingest, HLS packaging, a small static HTTP server and the
# open-in-player command (modules/media-stream).
#
#   media-stream package INPUT --out DIR [--segment-seconds N] [--camera]
#       file, /dev/video* UVC camera, or a declared network input
#       (http(s), hls, rtsp, rtmp(s), srt) -> DIR/index.m3u8 + seg-*.ts
#   media-stream serve DIR [--bind ADDR] [--port N] [--open] [--player P]
#       HTTP/HLS server with GET, HEAD, byte Range and safe paths; optionally
#       shows the stream in mpv or the desktop opener
#   media-stream open TARGET [--player xdg-open|mpv]
#   media-stream kind INPUT
#
# The server is Rust std (no auth, no upload); bind loopback by default and
# choose a LAN address explicitly when a phone or camera on the local network
# needs to fetch a preview. ffmpeg/ffprobe, mpv and xdg-open are pinned Nix
# paths baked into the binary, so nothing is resolved through PATH.
#
# Gaps, plainly: `ingest` launches the pinned MediaMTX multi-protocol server
# (RTSP/RTMP/SRT/HLS/WebRTC) with generated typed config; local camera audio
# (ALSA/Pulse) is not selected in the camera branch yet, and VOD HLS/HTTP
# serving/open work today. Choose a LAN bind explicitly for phone/DJI push.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.media-stream;
in
{
  options.media-stream = {
    outDir = mkOption {
      type = types.str;
      default = "out";
      description = "Where HLS packages land unless --out says otherwise.";
    };
    bind = mkOption {
      type = types.str;
      default = "127.0.0.1";
      description = "Address `serve` binds by default; use a LAN address for phone/camera previews.";
    };
    port = mkOption {
      type = types.ints.between 1024 65535;
      default = 8080;
      description = "TCP port `serve` binds by default.";
    };
    segmentSeconds = mkOption {
      type = types.ints.between 1 60;
      default = 4;
      description = "HLS segment length `package` asks ffmpeg for.";
    };
    player = mkOption {
      type = types.enum [
        "xdg-open"
        "mpv"
      ];
      default = "xdg-open";
      description = "Default opener for `serve --open` and `open`.";
    };
    rtspPort = mkOption {
      type = types.ints.between 1024 65535;
      default = 8554;
      description = "MediaMTX RTSP ingest port.";
    };
    rtmpPort = mkOption {
      type = types.ints.between 1024 65535;
      default = 1935;
      description = "MediaMTX RTMP ingest port.";
    };
    hlsPort = mkOption {
      type = types.ints.between 1024 65535;
      default = 8888;
      description = "MediaMTX HLS playback port.";
    };
    webrtcPort = mkOption {
      type = types.ints.between 1024 65535;
      default = 8889;
      description = "MediaMTX WebRTC playback port.";
    };
    srtPort = mkOption {
      type = types.ints.between 1024 65535;
      default = 8890;
      description = "MediaMTX SRT ingest port.";
    };
  };

  config.perSystem =
    { pkgs, config, ... }:
    let
      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "media-stream";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          FFMPEG = lib.getExe' pkgs.ffmpeg "ffmpeg";
          FFPROBE = lib.getExe' pkgs.ffmpeg "ffprobe";
          XDG_OPEN = lib.getExe' pkgs.xdg-utils "xdg-open";
          MPV = lib.getExe pkgs.mpv;
          MEDIAMTX = lib.getExe pkgs.mediamtx;
          MEDIA_STREAM_OUT_DIR = cfg.outDir;
          MEDIA_STREAM_BIND = cfg.bind;
          MEDIA_STREAM_PORT = toString cfg.port;
          MEDIA_STREAM_SEGMENT_SECONDS = toString cfg.segmentSeconds;
          MEDIA_STREAM_PLAYER = cfg.player;
          MEDIA_STREAM_RTSP_PORT = toString cfg.rtspPort;
          MEDIA_STREAM_RTMP_PORT = toString cfg.rtmpPort;
          MEDIA_STREAM_HLS_PORT = toString cfg.hlsPort;
          MEDIA_STREAM_WEBRTC_PORT = toString cfg.webrtcPort;
          MEDIA_STREAM_SRT_PORT = toString cfg.srtPort;
          # The tests are checks.media-stream.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "media-stream";
              description = "Media ingest, HLS packaging, HTTP review server and player open";
            };
          });
    in
    {
      packages.media-stream = crate;

      checks.media-stream =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "media-stream-tests";
          };

      checks.media-stream-rules = config.kagamizo.leanCheck {
        name = "media-stream-rules";
        source = ./_lean/Http.lean;
        facts = "";
      };
    };
}
