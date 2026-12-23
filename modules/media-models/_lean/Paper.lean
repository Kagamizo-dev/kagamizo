/-
The media-models module's paper: the open-weights-only media model catalog,
with the coverage rule proved in Lean. Checked by checks.paper-media-models
(../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "media-models",
  title := "An open-weights-only media model catalog, and the coverage rule that keeps a task off a closed model",
  abstract := "Every media task the repository runs — a still, an edit, a shot, an upscale, interpolated frames, a voice, a score, a transcript, separated stems — needs a model, and the convenient default is almost always a closed one. This module declares one catalog: each task names the model it starts on, and each model records whether its weights are open, the Hugging Face repository, its license and whether commercial use is allowed. No declared model may be closed and no default may be one; evaluation refuses it, the tool's `best` refuses it, and Lean proves that a catalog passing the coverage rule has an open default for every task. OpenRouter hosts no open-weight image or audio generator, so those tasks are declared local and point at an open repository the GPU driver runs; the one hosted entry is the open-weight video model minimax/hailuo-3.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "The repository must never bind a media task to a closed model (the owner's rule, this session), but a task's model was previously a string literal in the tool that used it: media-gen defaulted to a closed Google image model and a closed Google audio model, and nothing connected a task to a declared, open alternative. The cost is not only licensing: a closed default is a dependency the repository cannot run itself, cannot pin by weights and cannot reason about, so the open path never gets built. This module makes the choice one typed declaration. Every task names its default, every model records its repository, license and openness, and a closed model is refused before a request is made, so the only way to add a task is to name an open model for it.",
      cites := ["openrouter", "hf"] },
    { kind := .lifecycle,
      body := "Declared: media-models.tasks.<task> = { default; modality; } and media-models.models.<id> = { task; service; model; openWeights; repository; license; commercialUse; note; verified; } live in default.nix, are asserted at evaluation (a missing, closed or mismatched default fails), and are baked into the binary as MEDIA_MODELS. Built: a Rust crate with the same two serde dependencies as its neighbours, whose Cargo.lock is that crate's lock with the package renamed. Run: tasks lists the tasks and modalities; list shows the models, optionally one task's; best returns the open default and refuses a closed one; verify asserts the invariants. Changed: a new model is a declaration and a `verified` date; a new task is a task plus its default. Retired: the module is deleted when the repository runs no model, which it never will.",
      cites := ["nix", "rustbelt"] },
    { kind := .pipeline,
      body := "Every push builds checks.media-models, which compiles and runs the crate tests: the fixture catalog parses, the invariants find a deliberately closed entry, best returns the declared default, best refuses a closed default and an unknown task, and list filters by task; and the baked catalog is asserted to be open-only and non-empty, so a closed default added in Nix fails the build. checks.media-models-rules runs Lean on Coverage.lean with the catalog rendered as facts, proving that a catalog passing the coverage predicates has an open default for every task, only known modalities, an entry for every expected task and no duplicate task. checks.paper-media-models holds this paper to the module, checks.languages keeps the tree in Rust, Lean and Nix, and the formatters hold the rest. The check calls no network.",
      cites := ["sadowski", "openrouter"] },
    { kind := .agents,
      body := "upkeep owns the module and writes its changes as code, because a new default is a capability with a license and a hardware consequence. security reviews it because the catalog decides which third-party weights a future GPU driver executes and from which repository; a closed or unlicensed default is a boundary problem, and the evaluation assertions are the first control. review holds the coverage rule and the license fields because a default with a forbidden commercial license, or a task quietly bound to a model of the wrong modality, does not crash — it produces work the owner cannot use. No lifecycle needs the owner: the catalog deploys nothing, touches no account and spends no money; running a local model waits on the GPU decision the media/multimodal plan item records.",
      cites := ["sadowski"] },
    { kind := .tools,
      body := "media-models tasks prints every task with its output modality and its default model, or the tasks as JSON. media-models list prints every declared model, or one task's models with --task, showing the task, service, commercial-use class and slug, and beneath each its repository and fitness note; --json emits the typed rows. media-models best TASK returns the model the task starts on and refuses a closed default, printing the model, repository, service, license, commercial class and note, or the typed model as JSON. media-models verify walks the whole catalog and prints `ok` with the task and model counts, or every problem it found and exits non-zero. Every command has help and fails loudly on an unknown task or a closed default.",
      cites := ["openrouter", "hf"] },
    { kind := .data,
      body := "The catalog is Nix data: ten tasks — text-to-image, image-edit, text-to-video, image-to-video, video-upscale, frame-interpolation, text-to-speech, music, transcription and stem-separation — and the models each may use. The hosted entry is minimax/hailuo-3 (MiniMax H3, open weights, read from OpenRouter's video listing on 2026-12-22 at $0.13 per output second). The local entries point at open Hugging Face repositories: FLUX.1-schnell and Qwen-Image for stills, Qwen-Image-Edit for edits, Wan 2.2 for image-to-video, LTX-2.5 and HunyuanVideo 1.5 as video alternatives, SeedVR2 for upscaling, RIFE for interpolation, Kokoro and Chatterbox for speech, ACE-Step, Stable Audio Open and YuE for music, whisper.cpp for transcripts and demucs-rs for stems. Each records its license, whether commercial use is allowed and the day it was read; nothing here is a downloaded cache.",
      cites := ["openrouter", "hf", "flux", "qwen", "ace"] },
    { kind := .design,
      body := "The design makes openness a type, not a convention. A model carries `openWeights`, and both the Nix evaluation and the Rust guard refuse a false one; a default must exist, be open, belong to its task and not forbid commercial use, and the catalog's problems are collected so the message names every offender at once. Tasks and models are two maps rather than one, because a task is a capability and a model is an artifact: several models can serve one task, but exactly one is the default. OpenRouter's public listings were read to decide the split, and they settled it: the image and audio endpoints offer only closed Google and OpenAI models, so an open default for those tasks cannot be hosted and must be local; the video listing offers minimax/hailuo-3, whose openness the media-pipeline catalog already declares. The Lean coverage rule reads the same declaration, so the proof and the tool cannot drift.",
      cites := ["rustbelt", "openrouter"] },
    { kind := .guarantees,
      body := "openAll_sound states that a catalog passing `openAll` declares no closed model, which is the property the whole module exists for: there is no path from a declared default to a closed weight. modalityAll_sound states that a catalog passing `modalityAll` names only modalities the flow knows, so a task cannot be bound to a model of the wrong kind. covers_sound states that a catalog passing `covers` has an entry for every expected task, so a task cannot be left without a model. tasksUnique_sound states that no task is declared twice. The rendered facts decide each predicate over the real catalog, so a closed default, an unknown modality, a missing task or a duplicate fails the check; and the Rust `best`/`guard` refuse a closed model at run time, so the guarantee holds for the tool as well as the declaration.",
      cites := ["sadowski", "rustbelt"] },
    { kind := .performance,
      body := "The module declares no performance target: it is a declaration and a lookup, and its own work is parsing a small JSON catalog and scanning it, which is microseconds. What it does control is the cost a later run inherits: the hosted video default records $0.13 per output second, and the local models record their VRAM and license constraints in the note, so a driver or a person chooses with the numbers in front of them rather than discovering them at the first render. The catalog is compiled into the binary, so `best` is a lookup with no network and no file read; `list` and `tasks` are the same. The build fetches nothing: the crate keeps the two-crate serde lock and the catalog is Nix data.",
      cites := ["openrouter", "nix"] },
    { kind := .priorWork,
      body := "The open media models the catalog names are the current open-weights state of the art: FLUX.1-schnell and Qwen-Image for text-to-image, Qwen-Image-Edit for instruction editing, the Wan 2.2 hybrid TI2V model for image-to-video, LTX-2 and HunyuanVideo 1.5 as video alternatives, SeedVR2 for video super-resolution, RIFE for frame interpolation, Kokoro and Chatterbox for speech, ACE-Step, Stable Audio Open and YuE for music, whisper.cpp for transcription and HTDemucs v4 through demucs-rs for source separation. OpenRouter's model and video listings are the hosted catalogue the one OpenRouter entry is read from, and Hugging Face is where every open repository lives. The module follows the repository's practice of typing a choice with consequences and proving the rule that choice must keep.",
      cites := ["flux", "qwen", "ace", "demucs", "whisper", "openrouter", "hf", "nix"] },
    { kind := .gaps,
      body := "The local entries are declarations, not wired drivers: the GPU host and ComfyUI or Diffusers runner that would execute FLUX, Qwen-Image, Wan 2.2, LTX-2, SeedVR2, RIFE, Kokoro, Chatterbox, ACE-Step, Stable Audio Open and YuE is the media/multimodal plan item, still waiting on the owner's GPU decision, so today only the analysis and stem tools of media-audio run. The `verified` date is null for most entries because their Hugging Face slugs were declared from the projects' repositories and not re-read live this session; a live `check` against the OpenRouter and Hugging Face catalogues is not yet a command, so a renamed slug fails only when a driver first runs it. media-gen's closed image and audio defaults are not yet rewired to read this catalog; that rewiring is the upkeep/media-models backlog item, and until it lands those two defaults remain a known violation. Commercial-use classes are recorded but not enforced on the hosted video path beyond the license field.",
      cites := ["openrouter", "hf"] }
  ],
  citations := [
    { key := "openrouter", title := "OpenRouter model and video listings", authors := ["OpenRouter"], year := 2026, source := .url "https://openrouter.ai/api/v1/models" },
    { key := "hf", title := "Hugging Face model hub", authors := ["Hugging Face"], year := 2026, source := .url "https://huggingface.co/models" },
    { key := "flux", title := "FLUX.1-schnell", authors := ["Black Forest Labs"], year := 2024, source := .url "https://huggingface.co/black-forest-labs/FLUX.1-schnell" },
    { key := "qwen", title := "Qwen-Image and Qwen-Image-Edit", authors := ["Qwen Team"], year := 2025, source := .url "https://huggingface.co/Qwen/Qwen-Image" },
    { key := "ace", title := "ACE-Step: A Step Towards Music Generation Foundation Model", authors := ["ACE-Step Team"], year := 2025, source := .url "https://github.com/ACE-Music/ACE-Step" },
    { key := "demucs", title := "Hybrid Transformers for Music Source Separation", authors := ["Simon Rouard", "Francisco Massa", "Alexandre Défossez"], year := 2023, source := .arxiv "2211.08553" },
    { key := "whisper", title := "Robust Speech Recognition via Large-Scale Weak Supervision", authors := ["Alec Radford", "Jong Wook Kim", "Tao Xu", "Greg Brockman", "Christine McLeavey", "Ilya Sutskever"], year := 2022, source := .arxiv "2212.04356" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "rustbelt", title := "RustBelt: Securing the Foundations of the Rust Programming Language", authors := ["Ralf Jung", "Jacques-Henri Jourdan", "Robbert Krebbers", "Derek Dreyer"], year := 2018, source := .doi "10.1145/3158154" },
    { key := "sadowski", title := "Lessons from Building Static Analysis Tools at Google", authors := ["Caitlin Sadowski", "Edward Aftandilian", "Alex Eagle", "Liam Miller-Cushon", "Ciera Jaspan"], year := 2018, source := .doi "10.1145/3188720" }
  ],
  theorems := [
    "openAll_sound",
    "modalityAll_sound",
    "covers_sound",
    "tasksUnique_sound"
  ],
  perf := [],
  checks := ["media-models", "media-models-rules", "paper-media-models", "languages", "formatting", "deadnix", "statix"],
  packages := ["media-models"],
  agents := ["upkeep", "security", "review"]
}
