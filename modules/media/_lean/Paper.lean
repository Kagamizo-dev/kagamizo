/-
The media module's paper: a typed catalog of action-camera clips, a
deterministic indexer over ffprobe, ffmpeg scenes and whisper.cpp, a
deterministic renderer over validated cut lists, the host services that run
them, and the Lean cut-list rule that bounds every render.
Checked by checks.paper-media (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "media",
  title := "Action-camera clips indexed and rendered on demand: a millisecond-typed catalog, a Lean cut-list rule and byte-identical renders",
  abstract := "Footage arrives as long action-camera files that are expensive to browse and easy to cut incorrectly. This module types each clip as a declared catalog entry with duration, resolution, codec, frame rate, scene cuts and whisper.cpp transcript, indexes incoming day folders with pinned ffprobe, ffmpeg and whisper-cli, and renders a cut list only after checking it against a Lean rule: segments are non-empty and inside the clip, ordered without overlap, on target within the declared tolerance, and no longer than media.maxClipSeconds. Rust and Lean share whole-millisecond arithmetic, and the renderer emits byte-identical output for the same cut list and source.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "A day of action-camera footage is many gigabytes of clips whose interesting moments are scattered through long takes. Finding a clip, knowing what was said in it, and cutting a short selection should be a query over typed data rather than a manual scrub, and a renderer driven by an agent must refuse a cut list that reads past a clip, overlaps itself, misses its requested length or produces an unbounded file. The module is the first half of that pipeline: it catalogs every incoming clip with technical metadata, scene cuts and a transcript, and renders a cut list only after the rule is validated, with the same millisecond numbers in Nix, Rust and Lean.",
      cites := ["ffmpeg", "whisper", "nix"] },
    { kind := .lifecycle,
      body := "Declared: media.sceneThreshold (0.4), media.whisperModel (ggerganov/whisper.cpp, ggml-small.en.bin, SHA-256 pinned), media.maxClipSeconds (120), media.toleranceMs (500), the incoming, catalog, cuts and renders directories, and the media.clips schema. Built: a Rust crate with FFMPEG, FFPROBE, WHISPER_CLI and the declared limits baked in at compile time, wrapped as media-index and media-render, and a host module that fetches the whisper model at build with its hash. Run on jingzo-host: media-index catalogs new files in <incoming>/<date> on a path unit and a 15-minute timer; media-render@NAME renders <cuts>/NAME.json to <renders>/NAME.mp4. Changed: a limit or model declaration and a rebuild. Retired: removing the host import removes the units and directories.",
      cites := ["nix", "ffmpeg", "systemd"] },
    { kind := .pipeline,
      body := "checks.media-clips builds the crate with its tests enabled, concatenates Clips.lean with the rendered limits (maxMs, toleranceMs, tolerance_below_max, length_bounded_declared and two example decisions at the boundary), and runs Lean. The crate tests walk the same validator cases as Lean, check declared limits are sane, check clip IDs and the typed fixture, check the filter graph, and run an index-and-render round trip over a synthetic ffmpeg testsrc and sine clip, asserting the two renders are byte-identical. checks.paper-media holds this paper; the sibling media checks (media-audio, media-edit, media-gen, media-models, media-pipeline, media-stream, media-yt and their rule checks) gate the other media modules. Transcription is not exercised in the check because the model is 488 MB and fetched only for the host.",
      cites := ["lean", "ffmpeg", "nix"] },
    { kind := .agents,
      body := "upkeep owns the schema, the Rust crate, the Lean rule and the host units; review holds the cut-list rule and the determinism claim because a wrong bound or encoder flag silently changes every render; design reviews the catalog and host layout. security reviews the host exposure because the indexer reads untrusted media files with ffmpeg and whisper and the render service takes JSON placed in a directory, so both run as the unprivileged media user with Nice, a 3 GiB memory cap on the indexer, and no network listener. The step that turns a request into a cut list belongs to another team and only has to produce the typed JSON. No owner credential is involved and no account is created; the whisper model is a public download pinned by hash.",
      cites := ["systemd", "ffmpeg"] },
    { kind := .tools,
      body := "media-index --incoming DIR --catalog DIR [--whisper-model FILE] [--threads N] [--force] scans date-named folders, accepts mp4, mov, mkv, m4v, webm and avi files, probes duration, dimensions, codec, frame rate and audio with ffprobe, finds scene cuts with ffmpeg's select gt(scene,threshold) filter and showinfo, transcribes through 16 kHz mono PCM and whisper-cli when a model is given, derives the ID from date and filename, and writes each clip atomically to catalog/<id>.json, leaving existing entries unless --force. media-render CUTLIST.json --catalog DIR checks the cut list against the source clip and the declared limits and either stops with --check or trims and concatenates segments with ffmpeg, libx264, one thread, bitexact flags and no metadata, writing through a .part.mp4 temporary file. Neither tool prints secrets or sends mail.",
      cites := ["ffmpeg", "whisper", "lean"] },
    { kind := .data,
      body := "The catalog schema is media.clips: id (lowercase dashed), source (<date>/<name> under incoming), date, durationMs, width, height, codec, fps, hasAudio, sceneThreshold, ascending scene times in milliseconds, optional whisperModel name, and transcript lines of startMs, endMs and text. The fixture example-clip.json is typed by Nix as media.clips.example and parsed by the Rust tests, so Nix, Rust and Lean agree on one source. A cut list is a source clip ID, a list of [startMs, endMs) segments and targetMs. Incoming footage is the owner's camera media stored on the host's volumes; the repository stores only the schema and fixture, never the media. The whisper model is a public Hugging Face file pinned by SHA-256 and fetched at build for the host.",
      cites := ["nix", "whisper", "ffmpeg"] },
    { kind := .design,
      body := "Every time is a whole number of milliseconds in Nix, Rust and Lean, so the rule has one arithmetic. Lean's Clips.lean defines Line, Clip, Segment, CutList, ordered, total, onTarget and valid: non-empty segments, each within the clip duration, ordered so each ends no later than the next starts, total within tolerance of target, and both target and total at most maxMs. Rust's validate in lib.rs mirrors the clauses and names each failure variant; serde denies unknown fields. Nix renders the declared limits after Clips.lean and decides tolerance_below_max plus boundary examples. The renderer builds one filter_complex graph of trim and atrim with setpts, concatenates, encodes with fixed x264 settings, a single thread, -map_metadata -1 and bitexact flags, then renames the temporary output, so identical inputs produce identical bytes.",
      cites := ["lean", "nix", "ffmpeg"] },
    { kind := .guarantees,
      body := "never_past_end: every segment of a valid cut list ends at or before the clip's duration. never_empty: every segment has startMs strictly less than endMs, so no empty segment is rendered. length_bounded: a valid cut list's total length is at most maxMs, and the rendered output is the segments' total. on_target: the total is within tolerance of targetMs in both directions. ordered_adjacent: ordered segments never overlap, each ending at or before the next starts. The check also decides tolerance_below_max for the declared tolerance and maximum, accepts a cut list of exactly the maximum length, and rejects one millisecond more; the Rust tests walk the same cases and verify a real synthetic render is byte-identical across two runs.",
      cites := ["lean", "ffmpeg"] },
    { kind := .performance,
      body := "One perf target is declared: media-clips, kind build, attribute checks.x86_64-linux.media-clips. Its method is Lean proving the cut list's bounds and deciding the declared maximum, plus the crate's tests including a synthetic index and a byte-identical double render. The number moves with the Lean proof terms and the crate's test graph, not with footage size. On the host, indexing is the expensive work: whisper small on two of four cores at Nice 15 under a 3 GiB cap, scene detection over each file with ffmpeg, and a path unit plus a 15-minute timer so a newly dropped day folder is cataloged promptly. Rendering is a single-threaded x264 job at Nice 10, bounded by maxClipSeconds, and the same cut list over the same source gives the same bytes.",
      cites := ["lean", "ffmpeg", "whisper", "systemd"] },
    { kind := .priorWork,
      body := "The pipeline composes established media tools rather than writing codecs: FFmpeg and ffprobe provide probing, scene detection, trimming and concatenation, with the documented select scene filter and x264 encoding flags; whisper.cpp provides local speech transcription with the ggml-small.en model chosen by the owner on 2026-11-04. The deterministic render settings follow the bitexact and metadata-stripping discipline used by reproducible media builds. Nix's purely functional deployment pins every tool and bakes the declared limits into the binary, and systemd path and timer units schedule the host services. Lean 4 states the cut-list rule as a small decidable predicate whose guarantees are kernel-checked, and Rust's validator mirrors it clause for clause in whole milliseconds.",
      cites := ["ffmpeg", "whisper", "nix", "systemd", "lean"] },
    { kind := .gaps,
      body := "Four gaps remain. First, the step that turns a natural-language request into a typed cut list is another team's and is not built here; the module only defines the JSON and the rule. Second, transcription is not covered by checks.media-clips because the 488 MB model is fetched only for the host, so a whisper-cli regression is caught only when the host indexes a clip. Third, the catalog holds one JSON file per clip and scans incoming day folders linearly; there is no database, search index or deletion policy, and a re-index needs --force. Fourth, the host services and the model fetch depend on the hetzner host import and its cache; the check proves the rule and the synthetic render but not a real action-camera file. The plan's later media modules cover editing, generation and streaming.",
      cites := ["whisper", "ffmpeg", "nix"] }
  ],
  citations := [
    { key := "lean", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021, source := .doi "10.1007/978-3-030-79876-5_37" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "ffmpeg", title := "FFmpeg documentation", authors := ["FFmpeg project"], year := 2026, source := .url "https://ffmpeg.org/documentation.html" },
    { key := "whisper", title := "whisper.cpp: Port of OpenAI's Whisper model in C/C++", authors := ["Georgi Gerganov"], year := 2026, source := .url "https://github.com/ggerganov/whisper.cpp" },
    { key := "systemd", title := "systemd.timer documentation", authors := ["systemd project"], year := 2026, source := .url "https://www.freedesktop.org/software/systemd/man/latest/systemd.timer.html" }
  ],
  theorems := ["never_past_end", "never_empty", "length_bounded", "on_target", "ordered_adjacent"],
  perf := ["media-clips"],
  checks := ["media-audio", "media-audio-rules", "media-clips", "media-edit", "media-gen", "media-models", "media-models-rules", "media-pipeline", "media-pipeline-rules", "media-stream", "media-stream-rules", "media-yt", "media-yt-rules", "paper-media", "languages", "languages-ratchet", "paths", "paths-scan"],
  packages := ["media-index", "media-render"],
  agents := ["upkeep", "review", "security", "design"]
}
