//! `media-pipeline` — the module's tool.
//!
//!   media-pipeline engines [--json]
//!   media-pipeline price PLAN.json
//!   media-pipeline plan BRIEF.json [--engine ID] [--out PLAN.json]
//!   media-pipeline validate PLAN.json
//!   media-pipeline render PLAN.json [--out DIR]
//!   media-pipeline simulate PLAN.json [--out DIR]
//!   media-pipeline brief-example
//!
//! A brief is typed JSON: title, width, height, fps, durationSeconds,
//! resolution and ordered shots (prompt, durationSeconds, optional dialogue and
//! sound). `plan` splits long shots at the selected open engine's segment cap,
//! emits draft then locked final render steps per segment when the engine has a
//! draft tier, marks native audio on the finals, and appends one assemble step.
//! `validate` re-derives those invariants; `render` drives the OpenRouter
//! hosted harness (submit/poll/download/assemble) for OpenRouter engines;
//! `simulate` runs synthetic ffmpeg clips on a GPU-less host.

use media_pipeline::{
    default_engine, default_out_dir, describe_engines, engines, max_duration_seconds, plan_brief,
    price_plan, render_openrouter, simulate_plan, validate_plan, Brief, Error, Plan, Service,
};
use std::fs;
use std::path::PathBuf;

const HELP: &str = "\
media-pipeline — open-weight video pipeline planner and OpenRouter harness

  media-pipeline engines [--json]     declared engines, caps, licenses, prices
  media-pipeline price PLAN.json      estimated USD cost of the plan
  media-pipeline plan BRIEF.json [--engine ID] [--out PLAN.json]
  media-pipeline validate PLAN.json   check a plan's invariants
  media-pipeline render PLAN.json [--out DIR]
                                      submit/poll/download/assemble on OpenRouter
  media-pipeline simulate PLAN.json [--out DIR]
                                      exercise the plan with synthetic clips
  media-pipeline brief-example        print the 45s OpenRouter H3 fixture

Default engine: minimax-h3-openrouter (OpenRouter minimax/hailuo-3, MiniMax H3
open weights, 5-15s, 2K, native stereo audio, $0.13/s). Local engines need a
GPU/ComfyUI driver; `simulate` only proves their control flow and assembly.
";

struct Args {
    words: Vec<String>,
    engine: Option<String>,
    out: Option<PathBuf>,
    json: bool,
}

fn parse(argv: &[String]) -> Args {
    let mut a = Args {
        words: Vec::new(),
        engine: None,
        out: None,
        json: false,
    };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--engine" => {
                i += 1;
                a.engine = argv.get(i).cloned();
            }
            "--out" => {
                i += 1;
                a.out = argv.get(i).cloned().map(PathBuf::from);
            }
            "--json" => a.json = true,
            other => a.words.push(other.to_string()),
        }
        i += 1;
    }
    a
}

fn read_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, Error> {
    let text = fs::read_to_string(path).map_err(|e| Error::Io(format!("{path}: {e}")))?;
    serde_json::from_str(&text).map_err(|e| Error::Shape(format!("{path}: {e}")))
}

fn run() -> Result<(), Error> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || matches!(argv[0].as_str(), "-h" | "--help" | "help") {
        print!("{HELP}");
        return Ok(());
    }
    let a = parse(&argv);
    let cmd = argv[0].as_str();
    let rest: Vec<String> = a.words.iter().skip(1).cloned().collect();
    let all = engines()?;

    match cmd {
        "engines" => {
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&all)
                        .map_err(|e| Error::Shape(format!("engines: {e}")))?
                );
            } else {
                print!("{}", describe_engines(&all));
            }
        }
        "plan" => {
            let brief_path = rest
                .first()
                .ok_or_else(|| Error::Io("plan needs BRIEF.json".into()))?;
            let brief: Brief = read_json(brief_path)?;
            let engine_id = a.engine.as_deref().unwrap_or(default_engine());
            let plan = plan_brief(&brief, &all, engine_id, max_duration_seconds())?;
            let json = serde_json::to_string_pretty(&plan)
                .map_err(|e| Error::Shape(format!("plan: {e}")))?;
            match a.out {
                Some(path) => {
                    if let Some(parent) = path.parent() {
                        if !parent.as_os_str().is_empty() {
                            fs::create_dir_all(parent)
                                .map_err(|e| Error::Io(format!("{}: {e}", parent.display())))?;
                        }
                    }
                    fs::write(&path, json).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
                    println!("{}", path.display());
                }
                None => println!("{json}"),
            }
        }
        "validate" => {
            let path = rest
                .first()
                .ok_or_else(|| Error::Io("validate needs PLAN.json".into()))?;
            let plan: Plan = read_json(path)?;
            let s = validate_plan(&plan, &all, max_duration_seconds())?;
            println!(
                "ok: {} segments, {} steps, {}s, engine {} via {}:{}",
                s.segments, s.steps, s.seconds, plan.engine, plan.service, plan.model
            );
        }
        "price" => {
            let path = rest
                .first()
                .ok_or_else(|| Error::Io("price needs PLAN.json".into()))?;
            let plan: Plan = read_json(path)?;
            match price_plan(&plan, &all, max_duration_seconds())? {
                Some(usd) => println!("estimated: ${usd:.2} ({}s at ${:.2}/s)", plan.duration_seconds, usd / f64::from(plan.duration_seconds)),
                None => println!("this engine is local: no per-second API price"),
            }
        }
        "render" => {
            let path = rest
                .first()
                .ok_or_else(|| Error::Io("render needs PLAN.json".into()))?;
            let plan: Plan = read_json(path)?;
            if plan.service != Service::Openrouter {
                return Err(Error::Io(format!(
                    "engine {} is local; render currently drives OpenRouter engines only (use simulate for local control flow)",
                    plan.engine
                )));
            }
            let out = a.out.unwrap_or_else(|| {
                std::env::var("MEDIA_OUT_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from(default_out_dir()))
            });
            let r = render_openrouter(&plan, &all, &out)?;
            println!(
                "{}\t{} segments\t{:.2}s measured{}",
                r.file.display(),
                r.segments,
                r.duration_seconds,
                r.cost_usd
                    .map(|c| format!("\t${c:.2} reported"))
                    .unwrap_or_default()
            );
        }
        "simulate" => {
            let path = rest
                .first()
                .ok_or_else(|| Error::Io("simulate needs PLAN.json".into()))?;
            let plan: Plan = read_json(path)?;
            let out = a.out.unwrap_or_else(|| {
                std::env::var("MEDIA_OUT_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from(default_out_dir()))
            });
            let sim = simulate_plan(&plan, &out)?;
            println!(
                "{}\t{} segments\t{:.2}s measured",
                sim.file.display(),
                sim.segments,
                sim.duration_seconds
            );
        }
        "brief-example" => {
            print!("{}", include_str!("../fixtures/openrouter-h3-45.json"));
        }
        other => {
            return Err(Error::Io(format!("unknown command: {other}\n\n{HELP}")));
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("media-pipeline: {e}");
        std::process::exit(1);
    }
}
