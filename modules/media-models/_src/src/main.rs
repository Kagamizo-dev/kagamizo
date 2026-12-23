//! `media-models` — the module's tool.
//!
//!   media-models tasks [--json]        the declared tasks and their modality
//!   media-models list [TASK] [--json]  every declared model, or one task's
//!   media-models best TASK [--json]    the model a task starts on (open only)
//!   media-models verify                check the catalog's invariants
//!
//! Every declared model is open weights; `best` refuses a closed default.
//! The catalog is declared in Nix (../../default.nix) and baked in.

use media_models::{Catalog, Error};

const HELP: &str = "\
media-models — the open-weights-only media model catalog

  media-models tasks [--json]        declared tasks and their output modality
  media-models list [TASK] [--json]  declared models, optionally one task's
  media-models best TASK [--json]    the open model a task starts on
  media-models verify                assert the catalog's invariants

No closed model is ever declared: best refuses one, and verify fails if any
default is not open weights.
";

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || matches!(argv[0].as_str(), "-h" | "--help" | "help") {
        print!("{HELP}");
        return;
    }
    let json = argv.iter().any(|a| a == "--json");
    let words: Vec<&str> = argv.iter().map(String::as_str).filter(|a| !a.starts_with("--")).collect();
    if let Err(e) = run(words.first().copied().unwrap_or(""), &words, json) {
        eprintln!("media-models: {e}");
        std::process::exit(1);
    }
}

fn run(cmd: &str, words: &[&str], json: bool) -> Result<(), Error> {
    let c = Catalog::baked()?;
    match cmd {
        "tasks" => {
            if json {
                print_json(&c.tasks)?;
            } else {
                for (name, t) in &c.tasks {
                    println!("{name:<20} {:<6} default {}", t.modality, t.default_model);
                }
            }
        }
        "list" => {
            let task = words.get(1).copied();
            let rows: Vec<_> = c.list(task).into_iter().collect();
            if json {
                print_json(&rows)?;
            } else {
                for (id, m) in rows {
                    println!(
                        "{id:<26} {:<10} {:<8} {:<11} {}",
                        m.task,
                        service_name(m.service),
                        m.commercial_use.name(),
                        m.model
                    );
                    println!("    {} · {}", m.repository, m.note);
                }
            }
        }
        "best" => {
            let task = words
                .get(1)
                .ok_or_else(|| Error::Spec("best needs TASK".into()))?;
            let m = c.best(task)?;
            if json {
                print_json(m)?;
            } else {
                println!("{} · {} · {}", task, m.model, m.repository);
                println!("  service {} · license {} · commercial {}", service_name(m.service), m.license, m.commercial_use.name());
                println!("  {}", m.note);
            }
        }
        "verify" => {
            let problems = c.problems();
            if problems.is_empty() {
                println!("ok: {} tasks, {} models, all open", c.tasks.len(), c.models.len());
            } else {
                for p in problems {
                    eprintln!("{p}");
                }
                std::process::exit(1);
            }
        }
        other => return Err(Error::Spec(format!("unknown command: {other}\n\n{HELP}"))),
    }
    Ok(())
}

fn service_name(s: media_models::Service) -> &'static str {
    match s {
        media_models::Service::Openrouter => "openrouter",
        media_models::Service::Local => "local",
    }
}

fn print_json<T: serde::Serialize>(value: &T) -> Result<(), Error> {
    println!(
        "{}",
        serde_json::to_string_pretty(value).map_err(|e| Error::Shape(e.to_string()))?
    );
    Ok(())
}
