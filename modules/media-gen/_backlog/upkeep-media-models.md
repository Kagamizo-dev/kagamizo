# upkeep: an open-weights-only media model catalog

Read AGENTS.md first. Kind: code (review passes it; security reviews it; the
owner signs off nothing here, because a catalog deploys nothing).

The repository must never bind a task to a closed model (the owner, this
session). Today `media-gen` hardcodes `google/gemini-nano-banana-3` (image)
and `google/lyria-3-clip-preview` (audio), both closed; `media-pipeline`
already prefers the open MiniMax H3. Make the choice a declaration.

Build `modules/media-models`:

1. A typed catalog `media-models.tasks.<task>` for `text-to-image`,
   `image-edit`, `text-to-video`, `image-to-video`, `video-upscale`,
   `frame-interpolation`, `text-to-speech`, `music`, `transcription` and
   `stem-separation`. Each entry records the OpenRouter slug (or the local
   `service = local` tool), `openWeights = true`, the Hugging Face
   repository, the weight license, a one-line fitness note and a `verified`
   date. No entry may be closed and no CC-BY-NC weight may be a default.
2. Open-weight candidates to pin and verify live (the owner's ask): image
   FLUX.2 / Qwen-Image / HiDream-I1; edit Qwen-Image-Edit / FLUX.1-Kontext;
   video minimax/hailuo-3 (MiniMax H3), Wan 2.2, LTX-2; audio open TTS
   (Kokoro, Chatterbox, Orpheus) and open music (ACE-Step, Stable Audio
   Open, YuE); upscale SeedVR2 / Real-ESRGAN; interpolation FILM / RIFE;
   stem separation demucs-rs (already adopted by `modules/media-audio`).
   MusicGen's weights are CC-BY-NC and are excluded.
3. A Rust `media-models` tool: `list`, `best --task T --open-only`, and
   `check` (queries OpenRouter's `/api/v1/models` live and fails if a
   declared slug is gone). The build check uses a committed, trimmed capture
   of the catalog, so no check calls the network.
4. Lean: a `task_covered` theorem that every task has a declared model whose
   output modality matches the task (mirrors `openrouter.routing`'s
   `routing_holds`).
5. Rewire `media-gen` to read the catalog and refuse a closed slug; replace
   the two closed defaults. Add a test that no default is closed.

Update the papers and this item's status as it lands. The open-weight music
models run locally and wait on the owner's GPU decision
(`media/multimodal`); the catalog declares them now and the local driver
follows.
