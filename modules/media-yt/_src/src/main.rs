//! `media-yt` — YouTube as a typed media provider through pinned yt-dlp.

use media_yt::{
    default_out_dir, default_provider, default_quality, default_rights, describe_formats,
    describe_info, describe_search, download, fetch_info, ingest, providers, resolve_urls, search,
    Fetch, License, Quality, RightsDraft, Use, YT_DLP,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

const HELP: &str = "\
media-yt — a declared provider (YouTube) through the pinned yt-dlp

  media-yt providers [--json]             declared providers and their hosts
  media-yt search QUERY [--limit N] [--json]
                                          search the provider's catalog
  media-yt info URL [--json]              metadata for one video/playlist
  media-yt formats URL [--json]           every format yt-dlp reports
  media-yt download URL [options]         save to --out (default ./out)
        [--out DIR] [--quality best|1080p|720p|480p|audio]
        [--audio-only] [--name SLUG] [--playlist]
  media-yt url URL [--quality Q] [--audio-only]
                                          print the direct media URL(s) for a
                                          player, ffmpeg or media-stream

  media-yt ingest URL --pool DIR [options]
                                          download the media and its sidecars
                                          into DIR/media-pool.json with the
                                          rights record attached
        --quality Q  --audio-only  --audio-format m4a|opus|mp3|wav|flac
        --write-info-json  --write-thumbnail
        --write-subs  --write-auto-subs  --sub-langs LANGS
        --section START-END       one passage, seconds or HH:MM:SS
        --license L  --use U (repeat)  --rights-holder NAME  --terms-url URL
        --commercial  --redistribute  --notes TEXT

Every URL's host is checked against the providers declared in Nix before
yt-dlp runs. Media-yt never reads cookies or passwords. `ingest` records
what the source's terms permit so a later analysis or render can refuse a
use the license does not allow.
";

struct Args {
    words: Vec<String>,
    out: Option<PathBuf>,
    pool: Option<PathBuf>,
    quality: Option<String>,
    name: Option<String>,
    provider: Option<String>,
    limit: Option<u32>,
    json: bool,
    audio_only: bool,
    playlist: bool,
    audio_format: Option<String>,
    write_info_json: bool,
    write_thumbnail: bool,
    write_subs: bool,
    write_auto_subs: bool,
    sub_langs: Option<String>,
    section: Option<String>,
    license: Option<String>,
    uses: Vec<String>,
    rights_holder: Option<String>,
    terms_url: Option<String>,
    commercial: Option<bool>,
    redistribution: Option<bool>,
    notes: Option<String>,
}

fn parse(argv: &[String]) -> Args {
    let mut a = Args {
        words: Vec::new(),
        out: None,
        pool: None,
        quality: None,
        name: None,
        provider: None,
        limit: None,
        json: false,
        audio_only: false,
        playlist: false,
        audio_format: None,
        write_info_json: false,
        write_thumbnail: false,
        write_subs: false,
        write_auto_subs: false,
        sub_langs: None,
        section: None,
        license: None,
        uses: Vec::new(),
        rights_holder: None,
        terms_url: None,
        commercial: None,
        redistribution: None,
        notes: None,
    };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--out" => {
                i += 1;
                a.out = argv.get(i).cloned().map(PathBuf::from);
            }
            "--pool" => {
                i += 1;
                a.pool = argv.get(i).cloned().map(PathBuf::from);
            }
            "--quality" => {
                i += 1;
                a.quality = argv.get(i).cloned();
            }
            "--audio-format" => {
                i += 1;
                a.audio_format = argv.get(i).cloned();
            }
            "--name" => {
                i += 1;
                a.name = argv.get(i).cloned();
            }
            "--provider" => {
                i += 1;
                a.provider = argv.get(i).cloned();
            }
            "--limit" => {
                i += 1;
                a.limit = argv.get(i).and_then(|v| v.parse().ok());
            }
            "--sub-langs" => {
                i += 1;
                a.sub_langs = argv.get(i).cloned();
            }
            "--section" => {
                i += 1;
                a.section = argv.get(i).cloned();
            }
            "--license" => {
                i += 1;
                a.license = argv.get(i).cloned();
            }
            "--use" => {
                i += 1;
                if let Some(u) = argv.get(i) {
                    a.uses.push(u.clone());
                }
            }
            "--rights-holder" => {
                i += 1;
                a.rights_holder = argv.get(i).cloned();
            }
            "--terms-url" => {
                i += 1;
                a.terms_url = argv.get(i).cloned();
            }
            "--notes" => {
                i += 1;
                a.notes = argv.get(i).cloned();
            }
            "--commercial" => a.commercial = Some(true),
            "--no-commercial" => a.commercial = Some(false),
            "--redistribute" => a.redistribution = Some(true),
            "--no-redistribute" => a.redistribution = Some(false),
            "--json" => a.json = true,
            "--audio-only" => a.audio_only = true,
            "--playlist" => a.playlist = true,
            "--write-info-json" => a.write_info_json = true,
            "--write-thumbnail" => a.write_thumbnail = true,
            "--write-subs" => a.write_subs = true,
            "--write-auto-subs" => a.write_auto_subs = true,
            other => a.words.push(other.to_string()),
        }
        i += 1;
    }
    a
}

fn fetch_of(a: &Args) -> Fetch {
    Fetch {
        audio_format: a.audio_format.clone(),
        write_info_json: a.write_info_json,
        write_thumbnail: a.write_thumbnail,
        write_subs: a.write_subs,
        write_auto_subs: a.write_auto_subs,
        sub_langs: a.sub_langs.clone(),
        section: a.section.clone(),
    }
}

/// The Nix-declared default rights with every command-line override applied.
fn rights_draft(a: &Args) -> media_yt::Result<RightsDraft> {
    let mut d = default_rights()?;
    if let Some(l) = &a.license {
        d.license = l.parse::<License>()?;
    }
    if !a.uses.is_empty() {
        d.allowed_uses = a
            .uses
            .iter()
            .map(|u| u.parse::<Use>())
            .collect::<media_yt::Result<Vec<_>>>()?;
    }
    if let Some(h) = &a.rights_holder {
        d.rights_holder = Some(h.clone());
    }
    if let Some(t) = &a.terms_url {
        d.terms_url = Some(t.clone());
    }
    if let Some(c) = a.commercial {
        d.commercial_allowed = c;
    }
    if let Some(r) = a.redistribution {
        d.redistribution_allowed = r;
    }
    if let Some(n) = &a.notes {
        d.notes = Some(n.clone());
    }
    Ok(d)
}

fn quality_of(a: &Args) -> media_yt::Result<Quality> {
    let raw = a.quality.as_deref().unwrap_or(default_quality());
    raw.parse::<Quality>()
}

fn check_provider(a: &Args, detected: &str) -> media_yt::Result<()> {
    if let Some(p) = &a.provider {
        if p != detected {
            return Err(media_yt::Error::Spec(format!(
                "URL belongs to provider {detected}, not --provider {p}"
            )));
        }
    }
    Ok(())
}

fn run() -> media_yt::Result<()> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || matches!(argv[0].as_str(), "-h" | "--help" | "help") {
        print!("{HELP}");
        return Ok(());
    }
    let cmd = argv[0].as_str();
    let a = parse(&argv[1..]);
    let url = a.words.first().map(String::as_str);

    match cmd {
        "providers" => {
            let all = providers()?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&all)
                        .map_err(|e| media_yt::Error::Shape(format!("providers: {e}")))?
                );
            } else {
                println!("default provider: {}", default_provider());
                println!("default quality:  {}", default_quality());
                println!("yt-dlp:           {YT_DLP}");
                for (name, p) in &all {
                    println!("{name}: {}", p.hosts.join(", "));
                }
            }
        }
        "search" => {
            if a.words.is_empty() {
                return Err(media_yt::Error::Spec("search needs QUERY".into()));
            }
            let query = a.words.join(" ");
            if let Some(p) = &a.provider {
                if p != default_provider() {
                    return Err(media_yt::Error::Spec(format!(
                        "search is served by provider {}, not {p}",
                        default_provider()
                    )));
                }
            }
            let page = search(&query, a.limit.unwrap_or(5))?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&page)
                        .map_err(|e| media_yt::Error::Shape(format!("search: {e}")))?
                );
            } else {
                print!("{}", describe_search(&page));
            }
        }
        "info" => {
            let url = url.ok_or_else(|| media_yt::Error::Spec("info needs URL".into()))?;
            let (provider, info) = fetch_info(url)?;
            check_provider(&a, &provider)?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&info)
                        .map_err(|e| media_yt::Error::Shape(format!("info: {e}")))?
                );
            } else {
                print!("{}", describe_info(&info));
            }
        }
        "formats" => {
            let url = url.ok_or_else(|| media_yt::Error::Spec("formats needs URL".into()))?;
            let (provider, info) = fetch_info(url)?;
            check_provider(&a, &provider)?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&info.formats)
                        .map_err(|e| media_yt::Error::Shape(format!("formats: {e}")))?
                );
            } else {
                print!("{}", describe_formats(&info));
            }
        }
        "url" => {
            let url = url.ok_or_else(|| media_yt::Error::Spec("url needs URL".into()))?;
            let all = providers()?;
            let (provider, _) = media_yt::provider_for(url, &all)?;
            check_provider(&a, provider)?;
            for u in resolve_urls(url, quality_of(&a)?, a.audio_only)? {
                println!("{u}");
            }
        }
        "download" => {
            let url = url.ok_or_else(|| media_yt::Error::Spec("download needs URL".into()))?;
            let all = providers()?;
            let (provider, _) = media_yt::provider_for(url, &all)?;
            check_provider(&a, provider)?;
            let dir = match &a.out {
                Some(d) => d.clone(),
                None => std::env::var("MEDIA_OUT_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from(default_out_dir())),
            };
            let path = download(
                url,
                &dir,
                quality_of(&a)?,
                a.audio_only,
                a.name.as_deref(),
                a.playlist,
                &fetch_of(&a),
            )?;
            println!("{}", path.display());
        }
        "ingest" => {
            let url = url.ok_or_else(|| media_yt::Error::Spec("ingest needs URL".into()))?;
            let dir = match &a.pool {
                Some(d) => d.clone(),
                None => std::env::var("MEDIA_YT_POOL_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from(default_out_dir())),
            };
            let draft = rights_draft(&a)?;
            let (manifest, entry) = ingest(
                url,
                &dir,
                quality_of(&a)?,
                a.audio_only,
                a.name.as_deref(),
                a.playlist,
                &fetch_of(&a),
                &draft,
            )?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&entry)
                        .map_err(|e| media_yt::Error::Shape(format!("ingest: {e}")))?
                );
            } else {
                println!("{}", entry.media.path);
                println!(
                    "  pool {} · {} · license {} · uses {}",
                    manifest.display(),
                    entry.id,
                    entry.rights.license,
                    entry
                        .rights
                        .allowed_uses
                        .iter()
                        .map(|u| u.name())
                        .collect::<Vec<_>>()
                        .join(",")
                );
            }
        }
        other => {
            return Err(media_yt::Error::Spec(format!(
                "unknown command: {other}\n\n{HELP}"
            )))
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("media-yt: {e}");
        std::process::exit(1);
    }
}

#[allow(dead_code)]
fn _keep_btree(_: BTreeMap<String, media_yt::Provider>) {}
