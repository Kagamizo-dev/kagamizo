//! `media-models` — the open-weights-only media model catalog
//! (modules/media-models).
//!
//! Every task in the repository's media flow is bound to a declared model
//! here, and every declared model is open weights: the repository must never
//! hand a task to a closed model (the owner's rule). OpenRouter hosts no
//! open-weight image or audio generator, so those tasks are declared
//! `service = local` and point at a Hugging Face repository; the one
//! OpenRouter entry is the open-weight video model `minimax/hailuo-3`.
//!
//! The catalog is declared in Nix and baked into the binary as
//! `MEDIA_MODELS`, so the module and the tool cannot disagree. The crate
//! tests parse it, refuse a closed model, and hold `best` to the declared
//! default. `../_lean/Coverage.lean` proves every task has an open default
//! whose output modality matches the task.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

pub const CATALOG_JSON: &str = env!("MEDIA_MODELS");

/* ------------------------------------------------------------------ errors */

#[derive(Debug)]
pub enum Error {
    Shape(String),
    Spec(String),
    Closed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Shape(m) => write!(f, "catalog shape: {m}"),
            Error::Spec(m) => write!(f, "{m}"),
            Error::Closed(m) => write!(f, "refused closed model: {m}"),
        }
    }
}

impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

/* ------------------------------------------------------------------- types */

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Service {
    Openrouter,
    Local,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CommercialUse {
    Allowed,
    Forbidden,
    Conditional,
}

impl CommercialUse {
    pub fn name(self) -> &'static str {
        match self {
            CommercialUse::Allowed => "allowed",
            CommercialUse::Forbidden => "forbidden",
            CommercialUse::Conditional => "conditional",
        }
    }
}

/// One declared model. `model` is the OpenRouter slug when `service` is
/// `openrouter`, else the tool the local driver runs; `repository` is the
/// Hugging Face repository that publishes the weights.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub task: String,
    pub service: Service,
    pub model: String,
    pub open_weights: bool,
    pub repository: String,
    pub license: String,
    pub commercial_use: CommercialUse,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    #[serde(rename = "default")]
    pub default_model: String,
    pub modality: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub tasks: BTreeMap<String, Task>,
    pub models: BTreeMap<String, Model>,
}

/// The output modalities a task's default may have. `text` covers
/// transcription and speech, `audio` music and stems, `image` and `video`
/// their picture forms.
pub const MODALITIES: &[&str] = &["image", "video", "audio", "text"];

impl Catalog {
    pub fn parse(json: &str) -> Result<Self> {
        serde_json::from_str(json).map_err(|e| Error::Shape(e.to_string()))
    }

    /// The catalog baked in at build time.
    pub fn baked() -> Result<Self> {
        Self::parse(CATALOG_JSON)
    }

    /// Every invariant a catalog must hold: a default exists, is open, and
    /// has a modality the task allows; and every model's task is declared.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (name, task) in &self.tasks {
            match self.models.get(&task.default_model) {
                None => out.push(format!("{name}: default {} is not declared", task.default_model)),
                Some(m) => {
                    if !m.open_weights {
                        out.push(format!("{name}: default {} is not open weights", task.default_model));
                    }
                    if m.task != *name {
                        out.push(format!(
                            "{name}: default {} belongs to task {}",
                            task.default_model, m.task
                        ));
                    }
                }
            }
            if !MODALITIES.contains(&task.modality.as_str()) {
                out.push(format!("{name}: unknown modality {}", task.modality));
            }
        }
        for (id, m) in &self.models {
            if !m.open_weights {
                out.push(format!("{id}: declared closed (openWeights is false)"));
            }
            if !self.tasks.contains_key(&m.task) {
                out.push(format!("{id}: task {} is not declared", m.task));
            }
        }
        out
    }

    /// The model a task starts on, refusing a closed default.
    pub fn best(&self, task: &str) -> Result<&Model> {
        let t = self
            .tasks
            .get(task)
            .ok_or_else(|| Error::Spec(format!("no such task {task}")))?;
        let m = self
            .models
            .get(&t.default_model)
            .ok_or_else(|| Error::Spec(format!("{task}: default {} is not declared", t.default_model)))?;
        guard(m)?;
        Ok(m)
    }

    /// Every model, or those of one task, sorted by id.
    pub fn list(&self, task: Option<&str>) -> Vec<(&str, &Model)> {
        self.models
            .iter()
            .filter(|(_, m)| task.map(|t| m.task == t).unwrap_or(true))
            .map(|(id, m)| (id.as_str(), m))
            .collect()
    }
}

/// Refuse a model that is not open weights.
pub fn guard(m: &Model) -> Result<()> {
    if m.open_weights {
        Ok(())
    } else {
        Err(Error::Closed(format!("{} ({})", m.model, m.license)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Catalog {
        Catalog::parse(
            r#"{
              "tasks": {
                "text-to-video": { "default": "minimax-hailuo-3", "modality": "video" },
                "stem-separation": { "default": "demucs-rs", "modality": "audio" }
              },
              "models": {
                "minimax-hailuo-3": {
                  "task": "text-to-video", "service": "openrouter", "model": "minimax/hailuo-3",
                  "openWeights": true, "repository": "MiniMaxAI/MiniMax-H3",
                  "license": "MiniMax H3 Community License", "commercialUse": "allowed",
                  "note": "5-15s, 2K, native stereo audio", "verified": "2026-12-22"
                },
                "demucs-rs": {
                  "task": "stem-separation", "service": "local", "model": "demucs",
                  "openWeights": true, "repository": "facebookresearch/demucs",
                  "license": "MIT", "commercialUse": "allowed",
                  "note": "HTDemucs v4, pure Rust"
                },
                "closed-thing": {
                  "task": "text-to-video", "service": "openrouter", "model": "vendor/closed",
                  "openWeights": false, "repository": "vendor/closed",
                  "license": "proprietary", "commercialUse": "forbidden", "note": "no"
                }
              }
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn fixture_parses_and_invariants_hold() {
        let c = fixture();
        assert_eq!(c.tasks.len(), 2);
        assert_eq!(c.models.len(), 3);
        // closed-thing is declared, so the catalog has a problem, but the two
        // declared defaults are fine.
        let problems = c.problems();
        assert!(problems.iter().any(|p| p.contains("closed-thing")), "{problems:?}");
        assert_eq!(c.best("text-to-video").unwrap().model, "minimax/hailuo-3");
        assert_eq!(c.best("stem-separation").unwrap().model, "demucs");
    }

    #[test]
    fn best_refuses_a_closed_default() {
        let mut c = fixture();
        c.tasks.get_mut("text-to-video").unwrap().default_model = "closed-thing".into();
        assert!(matches!(c.best("text-to-video"), Err(Error::Closed(_))));
        assert!(c.best("no-such-task").is_err());
    }

    #[test]
    fn list_filters_by_task() {
        let c = fixture();
        assert_eq!(c.list(None).len(), 3);
        let video = c.list(Some("text-to-video"));
        assert_eq!(video.len(), 2);
        assert!(video.iter().all(|(_, m)| m.task == "text-to-video"));
    }

    #[test]
    fn the_baked_catalog_is_open_only() {
        // The real catalog baked by Nix must have no closed model.
        let c = Catalog::baked().unwrap();
        assert!(c.problems().is_empty(), "{:?}", c.problems());
        assert!(!c.tasks.is_empty());
    }
}
