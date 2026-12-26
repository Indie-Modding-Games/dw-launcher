use std::path::Path;

use super::constants::{PROBE_TIMEOUT, SOFTWARE_KIND, VULKAN14};
use super::drivers::vendor;
use super::probe::run_probe;
use super::software::{software_env, software_manifest};
use super::{Graphics, GraphicsCheck, Probe, ProbeResult, Vendor};
use crate::diagnosis;
use crate::launch::GraphicsFlags;
use crate::log_line;
use crate::store::Game;

pub fn decide(system: Option<&Probe>, rescued: bool, fallback: Option<&Probe>) -> Graphics {
    match system {
        None => Graphics::Unknown,
        Some(probe) if probe.result == ProbeResult::Ok => {
            if probe.gpu.as_ref().is_some_and(|g| g.kind == SOFTWARE_KIND) {
                Graphics::Software
            } else if probe.compatible {
                Graphics::Compatible
            } else {
                Graphics::Hardware
            }
        }
        Some(_) if rescued => Graphics::Compatible,
        Some(_) => match fallback {
            Some(probe) if probe.result == ProbeResult::Ok => Graphics::Fallback,
            _ => Graphics::Blocked,
        },
    }
}

impl GraphicsCheck {
    pub fn unknown() -> Self {
        Self {
            graphics: Graphics::Unknown,
            gpu: None,
            vendor: Vendor::Other,
            reason: None,
            detail: String::new(),
            compat_rescues: false,
            env: Vec::new(),
            advice: Vec::new(),
            meanwhile: None,
            report: String::new(),
            diagnosis: None,
        }
    }

    pub fn offers_vulkan14(&self) -> bool {
        self.gpu.as_ref().is_some_and(|g| {
            let mut parts = g.api.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
            (parts.next().unwrap_or(0), parts.next().unwrap_or(0)) >= VULKAN14
        })
    }
}

/// What the game's own check answered, in the ways Play can start it.
#[derive(Debug, Default)]
pub struct Answers {
    pub system: Option<Probe>,
    pub rescue: Option<Probe>,
    pub fallback: Option<Probe>,
}

/// When the chosen floor fails, the card is tried with --compatible, which Play then adds.
pub fn ask(program: &Path, game: &Game, compatibility: bool) -> Answers {
    let chosen = GraphicsFlags { compatibility, ..Default::default() }.args(game);
    let relaxed = GraphicsFlags { compatibility: true, ..Default::default() }.args(game);
    let system = run_probe(program, &chosen, &[], PROBE_TIMEOUT);
    let rescue = if failed(system.as_ref()) && chosen != relaxed { run_probe(program, &relaxed, &[], PROBE_TIMEOUT) } else { None };
    Answers { system, rescue, fallback: None }
}

fn failed(probe: Option<&Probe>) -> bool {
    probe.is_some_and(|p| p.result != ProbeResult::Ok)
}

/// The check the page shows, from the answers.
pub fn judge(answers: &Answers, os: &str) -> GraphicsCheck {
    let Answers { system, rescue, fallback } = answers;
    let compat_rescues = rescue.as_ref().is_some_and(|p| p.result == ProbeResult::Ok);
    let graphics = decide(system.as_ref(), compat_rescues, fallback.as_ref());
    let gpu = if compat_rescues { rescue.as_ref() } else { system.as_ref() }.and_then(|p| p.gpu.clone());
    let reason = system.as_ref().filter(|p| p.result != ProbeResult::Ok || p.compatible).map(|p| p.result);
    let found = system.as_ref().and_then(|p| p.diagnosis.clone());
    let reasons = match (&found, system.as_ref()) {
        (Some(d), _) => d.reasons.clone(),
        (None, Some(probe)) => diagnosis::legacy(probe),
        (None, None) => Vec::new(),
    };
    let advice = diagnosis::advise_all(&reasons, os, false);
    GraphicsCheck {
        graphics,
        vendor: vendor(gpu.as_ref().map_or(0, |g| g.vendor_id)),
        gpu,
        reason,
        detail: system.as_ref().map(|p| p.detail.clone()).unwrap_or_default(),
        compat_rescues,
        env: Vec::new(),
        report: diagnosis::report(found.as_ref(), &advice, &[]),
        advice,
        meanwhile: diagnosis::meanwhile(graphics),
        diagnosis: found,
    }
}

/// A computer's check. When no card passes even with --compatible, the package's software driver is tried.
pub fn check_graphics(game: &Game, compatibility: bool) -> GraphicsCheck {
    let program = game.game_program();
    let mut answers = ask(&program, game, compatibility);
    let mut env = Vec::new();
    if failed(answers.system.as_ref()) && answers.rescue.as_ref().is_none_or(|p| p.result != ProbeResult::Ok) {
        if let Some(manifest) = software_manifest(game) {
            env = software_env(&manifest);
            let chosen = GraphicsFlags { compatibility, ..Default::default() }.args(game);
            answers.fallback = run_probe(&program, &chosen, &env, PROBE_TIMEOUT);
        }
    }
    let mut check = judge(&answers, std::env::consts::OS);
    if check.graphics == Graphics::Fallback {
        check.env = env;
    }
    log_check(&check);
    check
}

pub fn log_check(check: &GraphicsCheck) {
    log_line!(
        "system check: {:?} ({}{})",
        check.graphics,
        check.gpu.as_ref().map_or("no GPU".to_string(), |g| format!("{}, {}", g.name, g.driver)),
        check.reason.map_or(String::new(), |r| format!(", {r:?}: {}", check.detail)),
    );
    if !check.advice.is_empty() {
        log_line!("graphics reasons: {}", check.advice.iter().map(|a| a.code.as_str()).collect::<Vec<_>>().join(", "));
    }
}
