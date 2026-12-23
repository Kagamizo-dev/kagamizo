/-
The dji-import module's paper: the DJI drone card's files as a declared
import, copied to the Desktop, held to their SHA-256, manifested, and
synced by rclone to Proton Drive and the private mirazo-media R2 bucket.
Checked by checks.paper-dji-import (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "dji-import",
  title := "The DJI drone card as a declared import: selected files, a SHA-256 manifest, and verified copies on the Desktop, Proton Drive and R2",
  abstract := "Drone footage arrives on a full exFAT microSD card whose files are half video, half on-board proxies, and the card is the only copy until it is put somewhere else. This module declares which extensions are copied and which are left on the card, copies them to a path declared in paths.runState, holds every copy to its source SHA-256, writes a manifest, and syncs and checks the folder with rclone on Proton Drive and the private R2 bucket mirazo-media.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "A DJI drone card fills up fast: the 59 GB card from November and December 2026 held 46 MP4 videos, 4 JPG photos and 8.1 GB of LRF proxies, with the desktop computer as the only place big enough to receive them. Copying by hand leaves three questions unanswerable afterwards: which files were meant to be copied, whether the copy is byte-identical to the card, and whether the cloud copies still match. The module answers all three as declarations and checks: the extension lists are typed options, the destination and card mount are declared paths, every file is hashed against its source, a manifest records the result, and both uploads are checked by rclone before the command reports success.",
      cites := ["sha256", "nix"] },
    { kind := .lifecycle,
      body := "Declared: djiImport.source gives the card's label and the include and exclude extension lists; djiImport.drive gives the proton-drive remote and folder; djiImport.r2 gives the private bucket, prefix and location; paths.runState declares the card mount, the Desktop destination and the private staging directory; secrets.profiles.dji names the rclone Proton Drive config and the derived R2 keys. Built: a Rust crate with the declaration baked in as compile-time constants and wrapped so pass-cli, secretspec, governance-authorize and rclone are on PATH. Run: status prints the declaration, import copies, verifies, writes manifest.json and uploads, verify holds a folder to its manifest. Changed: an extension or target is one option change and a rebuild. Retired: the module is deleted once old cards are archived, with the same tools left for other imports.",
      cites := ["nix", "rustbelt"] },
    { kind := .pipeline,
      body := "Every push builds checks.dji-import, which compiles the crate and runs its tests: the selection rule against the cases the Lean selected decides, a manifest write and verify round trip over a temporary folder, and a copy that verifies and resumes a tampered file. checks.dji-import-rules runs Lean on DjiImport.lean with the declared include and exclude lists rendered as facts, deciding the rule on MP4, JPG and LRF. checks.paper-dji-import holds this paper to the module; checks.languages and checks.languages-ratchet keep the tree in Rust, Lean and Nix, checks.paths and checks.paths-scan hold the declared paths, and checks.infra validates the bucket resource added to the Cloudflare layer. The import itself is run by hand on the Yoga; no CI job has the card or the secrets.",
      cites := ["rclone", "nix"] },
    { kind := .agents,
      body := "upkeep owns the module: the typed declaration, the Rust crate and the Lean rule. security reviews it because the rclone config carries the Proton Drive session and the R2 keys; the config is written only to a mode-700 private directory as a mode-600 file and removed when the run ends, and no value is ever printed. review holds the selection rule and the manifest format because an extension list error silently loses footage. No lifecycle needs the owner: the card is already mounted by the desktop automounter, no account is created or changed, and governance-authorize allows the controller to reach the Proton and Cloudflare accounts. The bucket itself is an ordinary OpenTofu resource of the Cloudflare layer.",
      cites := ["sha256"] },
    { kind := .tools,
      body := "dji-import status prints the card, destination, extension lists and targets. dji-import import copies every selected file, verifying by SHA-256; a file of the same size already at the destination is hashed and kept when equal, so an interrupted 54 GB copy resumes. It then writes manifest.json beside the files, calls governance-authorize for cloudflare and proton, and runs rclone as a pinned subprocess: copy with checksum and four transfers to r2:mirazo-media/dji/2026-11, then rclone check one-way, and the same for proton-drive:Media/Videos/DJI/2026-11. The keys come from secretspec under the dji profile: RCLONE_PROTON_DRIVE_CONFIG, R2_ACCESS_KEY_ID and R2_SECRET_ACCESS_KEY. Flags --no-r2 and --no-drive skip one target. dji-import upload verifies the destination against its manifest and then uploads, reading no card; dji-import verify only checks the destination against its manifest.",
      cites := ["rclone", "r2"] },
    { kind := .data,
      body := "The input is the card's directory tree: DCIM/DJI_001 holds the MP4 videos, JPG photos and LRF proxies; MISC holds the THM thumbnails, SCR files and AC006.db; LOST+FOUND was empty. The include list mp4, jpg, thm, scr, db takes 46 MP4, 4 JPG, 50 THM, 50 SCR and one db (about 54 GB); the exclude list lrf leaves the 46 proxies behind. The output is the Desktop folder DJI-2026-11-29 with the same relative paths and a manifest.json of class dji-footage, tool, source JSON, count, bytes and one entry per file (path, bytes, sha256). Copies land on Proton Drive under Media/Videos/DJI/2026-11 and in R2 at dji/2026-11. Nothing is personal metadata beyond the owner's own footage; the repository stores no media.",
      cites := ["sha256", "rclone"] },
    { kind := .design,
      body := "Three layers, as the repository asks. Lean's DjiImport.lean states the rule: selected is the include list contains the lowercased extension and the exclude list does not; manifest maps the filtered files to entries and pinned requires 64 hex characters. Rust's selected and copy_one implement the rule and the copy, hashing while writing to a .dji-import-part file and renaming only when the hashes match, so a crash never leaves a file that looks complete. Nix bakes the declaration in as compile-time constants (DJI_IMPORT_CARD, DJI_IMPORT_DEST, the lists, the remotes and the tool paths), so the binary cannot disagree with the module, and a small makeWrapper adds PATH entries and the pass-cli key provider without any shell script of our own.",
      cites := ["nix", "rustbelt"] },
    { kind := .guarantees,
      body := "selected_in_include: a selected extension is in the include list. excluded_not_selected: an extension in the exclude list is never selected, so the LRF proxies cannot be copied by any include entry. manifest_paths_source: every manifest entry names a selected card file, so the manifest cannot list something the rule would not take. pinned_hash_wellformed: a pinned entry's hash is 64 hex characters. Beyond Lean, the crate's tests hold the Rust selection to the same cases and prove by execution that a manifest round trip verifies, a tampered file is reported, a stray file is reported, and a same-size corrupt copy is rewritten from the source with the right hash.",
      cites := ["sha256", "rustbelt"] },
    { kind := .performance,
      body := "No perf target is declared. The run is I O bound: the card holds about 54 GB of included files, the copy reads and writes that once, and each file's hash is computed while it is written, so the destination is read a second time to confirm the copy seen on the card. A resumed run hashes both sides only for files already present. The manifest walk hashes the destination once more (reading 54 GB from NVMe in under a minute); uploads are the long tail, bandwidth bound to R2 and the beta Proton Drive remote, with four transfers and eight checkers and one-minute rclone stats. rclone reports progress on stderr; nothing prints a secret. The checks are pure unit tests and a Lean decision, taking seconds.",
      cites := ["sha256", "rclone"] },
    { kind := .priorWork,
      body := "The design borrows the manifest-and-verify pattern from the repository's migration exporter, itself following the backup tradition of a checksummed file list (rsync and its integrity checks) rather than a trusted copy. SHA-256 is NIST's hash standard; the Rust implementation is the sha2 crate, and RustBelt's result on safe Rust is why the memory safety of the tool is an assumption the ecosystem carries. rclone is the transport: its copy and check commands and its S3 backend for Cloudflare R2 replace a bespoke uploader, and Proton Drive's protondrive remote is what its maintainers ship. Nix's purely functional deployment pins every one of these tool versions and bakes the declaration into the binary, the same pattern the neighbouring modules media-yt and migration follow.",
      cites := ["rsync", "sha256", "rclone", "r2", "nix"] },
    { kind := .gaps,
      body := "Three gaps remain. First, the card mount is assumed: the desktop automounter puts the exFAT volume at /run/media/user/4A21-0000, and a card with another label fails cleanly but is not mounted by this tool. Second, the rclone protondrive remote is beta and a 54 GB upload is slow; an interrupted upload is retried by rerunning copy, but progress is only rclone's own statistics. Third, manifest.json is written from the destination after the copy, so the hash comparison is against the card at copy time while later tampering is caught only by dji-import verify. A per-file progress ledger that resumes uploads from a manifest is the next improvement. A live smoke check is manual, as on the media modules.",
      cites := ["rclone", "r2"] }
  ],
  citations := [
    { key := "sha256", title := "FIPS PUB 180-4: Secure Hash Standard (SHS)", authors := ["National Institute of Standards and Technology"], year := 2015, source := .doi "10.6028/NIST.FIPS.180-4" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "rustbelt", title := "RustBelt: Securing the Foundations of the Rust Programming Language", authors := ["Ralf Jung", "Jacques-Henri Jourdan", "Robbert Krebbers", "Derek Dreyer"], year := 2018, source := .doi "10.1145/3158154" },
    { key := "rclone", title := "rclone documentation", authors := ["rclone contributors"], year := 2026, source := .url "https://rclone.org/docs/" },
    { key := "r2", title := "Cloudflare R2 documentation", authors := ["Cloudflare"], year := 2026, source := .url "https://developers.cloudflare.com/r2/" },
    { key := "rsync", title := "The rsync algorithm", authors := ["Andrew Tridgell", "Paul Mackerras"], year := 1996, source := .url "https://rsync.samba.org/tech_report/" }
  ],
  theorems := ["selected_in_include", "excluded_not_selected", "manifest_paths_source", "pinned_hash_wellformed"],
  perf := [],
  checks := ["dji-import", "dji-import-rules", "paper-dji-import"],
  packages := ["dji-import"],
  agents := ["upkeep", "security", "review"]
}
