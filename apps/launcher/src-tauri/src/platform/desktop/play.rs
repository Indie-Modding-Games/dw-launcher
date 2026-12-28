use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::Ordering;
use std::time::Instant;

use tauri::{AppHandle, Manager};

use super::DesktopPlatform;
use crate::commands::types::PhoneGraphics;
use crate::content;
use crate::crash::{self, Kind, Session};
use crate::diagnosis;
use crate::events::{self, GameExit};
use crate::failure::{code, Failure, Result};
use crate::graphics_step::{self, GraphicsStep, StepOptions};
use crate::launch::{self, ExitReason, GraphicsFlags};
use crate::log_line;
use crate::platform::{Play, PlayCheck};
use crate::settings::LaunchMode;
use crate::store::{Game, GameStore};
use crate::system_check::{self, Graphics, GraphicsCheck};
use crate::AppState;

pub(super) const MAIN_WINDOW: &str = "main";
const LOG_TAIL_LINES: usize = 30;

impl Play for DesktopPlatform {
    const PLAY_CHECKS: &'static [PlayCheck] = &[PlayCheck::Running, PlayCheck::Game, PlayCheck::Content, PlayCheck::Space];

    fn has_game(&self, data: &Path) -> bool {
        GameStore::new(data).current().is_some()
    }

    fn content_missing(&self, _app: &AppHandle, data: &Path) -> Option<Failure> {
        let content = content::content_folder(data);
        (!content::has_base_pack(&content)).then(|| Failure::new(code::MISSING_FILE, content.display().to_string()))
    }

    // The usual start probes the GPU and falls back to the package's software driver; the manual launch modes skip
    // that decision. Nothing here refuses the start: a game that cannot start writes why to its log.
    async fn play(&self, app: &AppHandle, state: &AppState, picks: &[String]) -> Result<()> {
        let settings = state.settings();
        let data = settings.data_folder();
        let game = GameStore::new(&data).current().ok_or_else(|| Failure::new(code::NO_GAME, ""))?;
        let launch_mode = settings.launch_mode;
        let graphics_flags = settings.graphics_flags();
        let auto = launch_mode == LaunchMode::Auto;
        let graphics = if auto {
            graphics_of(state, &game, false, graphics_flags.compatibility).await
        } else {
            log_line!("launch mode {launch_mode}: skipping the GPU check");
            GraphicsCheck::unknown()
        };
        // The check may have dropped the step (a new driver).
        let step = if auto { state.settings().graphics_step } else { settings.graphics_step };
        if graphics.graphics == Graphics::Blocked {
            log_line!("no GPU can run the game: starting it anyway to see what the game reports");
        }
        if state.game_running.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let LaunchPlan { mut env, flags, on_software, ran_on } = plan_launch(&game, &graphics, launch_mode, step, graphics_flags);
        let has_software = system_check::software_manifest(&game).is_some();
        env.extend(settings.game_env());
        env.push((crash::BLACK_BOX_ENV.into(), crash::black_box(&data).into()));
        let child = match launch::start(&game, &data, settings.uses_default_data_folder(), &env, flags, picks, &settings.game_args()) {
            Ok(child) => child,
            Err(failure) => {
                state.game_running.store(false, Ordering::SeqCst);
                return Err(failure);
            }
        };
        if graphics.graphics == Graphics::Fallback {
            log_line!("no GPU can run the game: starting it on the software driver");
        }
        log_line!("the game {} started", game.version);
        let session = Session::new(&game.version, graphics.gpu.as_ref(), child.id());
        session.begin(&data);
        if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
            let _ = window.hide();
        }
        let run = Run {
            app: app.clone(),
            log: launch::game_log(&data),
            data,
            session,
            auto,
            ran_on,
            options: StepOptions { vulkan13: graphics.offers_vulkan14() && launch::knows_vulkan13(&game), compatible: launch::knows_modes(&game), software: has_software },
            offer_software: !on_software && has_software,
            offer_compatible: !on_software && !flags.compatibility && launch::knows_modes(&game),
            gpu_key: graphics_step::gpu_key(graphics.gpu.as_ref()),
            game,
            graphics,
            started: Instant::now(),
        };
        std::thread::spawn(move || run.wait(child));
        Ok(())
    }

    // No game package to probe on a phone; on a computer the installed game's probe answers.
    async fn graphics(&self, _app: &AppHandle, state: &AppState, again: bool) -> (Option<GraphicsCheck>, Option<PhoneGraphics>) {
        let compatibility = state.settings().compatibility_mode;
        let graphics = match GameStore::new(&state.data_folder()).current() {
            Some(game) => Some(graphics_of(state, &game, again, compatibility).await),
            None => None,
        };
        (graphics, None)
    }
}

/// How the game starts: its environment and flags, and the graphics step it runs on.
struct LaunchPlan {
    env: Vec<(OsString, OsString)>,
    flags: GraphicsFlags,
    on_software: bool,
    ran_on: GraphicsStep,
}

/// The usual start follows the graphics step an earlier failed start left; the manual launch modes pick their own.
fn plan_launch(game: &Game, graphics: &GraphicsCheck, launch_mode: LaunchMode, step: GraphicsStep, graphics_flags: GraphicsFlags) -> LaunchPlan {
    let auto = launch_mode == LaunchMode::Auto;
    let software_step = auto && step == GraphicsStep::Software;
    let mut env = if launch_mode == LaunchMode::Software || software_step {
        system_check::software_env_for(game)
    } else {
        graphics.env.clone()
    };
    if launch_mode == LaunchMode::Software && env.is_empty() {
        log_line!("launch mode software: this game has no software driver, starting it with the system's");
    }
    let mut flags = if auto { graphics_flags.with_step(step) } else { graphics_flags };
    if auto && graphics.compat_rescues && launch::knows_modes(game) {
        flags.compatibility = true;
    }
    if auto && step != GraphicsStep::Card {
        log_line!("graphics step {step:?} after an earlier failed start");
    }
    let on_software = !env.is_empty() && (launch_mode == LaunchMode::Software || software_step || graphics.graphics == Graphics::Fallback);
    let ran_on = if on_software {
        GraphicsStep::Software
    } else if flags.compatibility || graphics.graphics == Graphics::Compatible {
        GraphicsStep::Compatible
    } else {
        step
    };
    if on_software || ran_on == GraphicsStep::Compatible {
        if let Some(reason) = diagnosis::reason_env(&graphics.advice) {
            env.push((diagnosis::REASON_ENV.into(), reason.into()));
        }
    }
    LaunchPlan { env, flags, on_software, ran_on }
}

// The check kept for a game folder and Vulkan floor, or a new one; a second caller waits for the check in progress.
async fn graphics_of(state: &AppState, game: &Game, again: bool, compatibility: bool) -> GraphicsCheck {
    let mut kept = state.graphics.lock().await;
    if let Some((dir, floor, check)) = kept.as_ref() {
        if !again && *dir == game.dir && *floor == compatibility {
            return check.clone();
        }
    }
    let probed = game.clone();
    let check = tauri::async_runtime::spawn_blocking(move || system_check::check_graphics(&probed, compatibility))
        .await
        .unwrap_or_else(|_| GraphicsCheck::unknown());
    *kept = Some((game.dir.clone(), compatibility, check.clone()));
    let mut settings = state.settings.lock().unwrap();
    if !graphics_step::still_holds(settings.graphics_step, &settings.graphics_step_gpu, check.gpu.as_ref()) {
        log_line!("graphics step {:?} dropped: the GPU or its driver changed", settings.graphics_step);
        settings.graphics_step = GraphicsStep::Card;
        settings.graphics_step_gpu.clear();
        let _ = settings.save();
    }
    check
}

struct Run {
    app: AppHandle,
    log: PathBuf,
    data: PathBuf,
    session: Session,
    auto: bool,
    ran_on: GraphicsStep,
    options: StepOptions,
    offer_software: bool,
    offer_compatible: bool,
    gpu_key: String,
    game: Game,
    graphics: GraphicsCheck,
    started: Instant,
}

impl Run {
    fn wait(self, mut child: Child) {
        let status = child.wait().ok();
        let code = status.and_then(|s| s.code());
        Session::end(&self.data);
        let failed = code != Some(0);
        log_line!("the game ended (exit {code:?})");
        let reason = launch::exit_reason(&self.game, code);
        let written = if failed { diagnosis::from_log_file(&self.log) } else { None };
        let next_step = if self.auto && !diagnosis::keeps_the_step(written.as_ref()) && graphics_step::failed_early(reason, self.started.elapsed()) {
            graphics_step::next_step(self.ran_on, self.options)
        } else {
            None
        };
        if let Some(next) = next_step {
            self.keep_step(next);
        }
        self.show_launcher();
        let tail = if failed { launch::tail(&self.log, LOG_TAIL_LINES) } else { Vec::new() };
        let graphics_failure = matches!(reason, Some(ExitReason::GraphicsStart) | Some(ExitReason::DeviceLost));
        let advice = diagnosis::exit_advice(written.as_ref(), &self.graphics.advice, graphics_failure, std::env::consts::OS);
        let meanwhile = if advice.is_empty() { None } else { diagnosis::exit_meanwhile(next_step, graphics_failure) };
        let report = diagnosis::report(written.as_ref().or(self.graphics.diagnosis.as_ref()), &advice, &tail);
        let state = self.app.state::<AppState>();
        let ending = status.filter(|_| failed).and_then(|status| crash::ending(status, reason));
        let crash = ending.map(|ending| {
            let seconds = self.started.elapsed().as_secs() as i64;
            crash::report(&self.data, &self.session, Kind::Exit, ending, &state.crash_player(), seconds)
        });
        if let Some(crash) = &crash {
            log_line!("crash report {}", crash.code);
            crash::record(&self.data, crash);
        }
        let exit = GameExit {
            code,
            failed,
            reason,
            offer_software: self.offer_software,
            offer_compatible: self.offer_compatible,
            next_step,
            log: tail,
            advice,
            meanwhile,
            report,
            crash: crash.as_ref().and_then(|crash| crash::notice(crash, state.settings().crash_reports)),
        };
        events::emit_game_exited(&self.app, exit);
        if let Some(mut crash) = crash {
            crash::complete(&self.data, &mut crash);
            tauri::async_runtime::block_on(state.send_crash_reports());
        }
    }

    fn keep_step(&self, next: GraphicsStep) {
        log_line!("the graphics failed early on {:?}: the next start uses {next:?}", self.ran_on);
        let state = self.app.state::<AppState>();
        let mut settings = state.settings.lock().unwrap();
        settings.graphics_step = next;
        settings.graphics_step_gpu = self.gpu_key.clone();
        let _ = settings.save();
    }

    fn show_launcher(&self) {
        self.app.state::<AppState>().game_running.store(false, Ordering::SeqCst);
        if let Some(window) = self.app.get_webview_window(MAIN_WINDOW) {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }
}
