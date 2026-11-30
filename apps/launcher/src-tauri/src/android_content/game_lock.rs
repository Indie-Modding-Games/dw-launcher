use std::fs;
use std::path::Path;

use super::constants::{CMDLINE_FILE, PROC_FOLDER};
use crate::android::contract::{GAME_PACKAGE, GAME_PROCESS_SUFFIX};
use crate::layout::GAME_LOCK_FILE;

pub fn game_running(files: &Path) -> bool {
    game_running_in(files, Path::new(PROC_FOLDER))
}

fn game_running_in(files: &Path, proc_root: &Path) -> bool {
    let Ok(text) = fs::read_to_string(files.join(GAME_LOCK_FILE)) else { return false };
    let Ok(pid) = text.trim().parse::<u32>() else { return false };
    let Ok(cmdline) = fs::read(proc_root.join(pid.to_string()).join(CMDLINE_FILE)) else { return false };
    let name = cmdline.split(|b| *b == 0).next().unwrap_or_default();
    name == format!("{GAME_PACKAGE}{GAME_PROCESS_SUFFIX}").as_bytes()
}

#[cfg(target_os = "android")]
pub fn watch_game(app: tauri::AppHandle) {
    use std::sync::atomic::Ordering;
    use tauri::Manager;

    use super::constants::GAME_POLL;
    use crate::events::{emit_game_exited, GameExit};

    std::thread::spawn(move || {
        let files = super::install::files_folder();
        loop {
            std::thread::sleep(GAME_POLL);
            let running = game_running(&files);
            let was = app.state::<crate::AppState>().game_running.swap(running, Ordering::SeqCst);
            if was == running {
                continue;
            }
            crate::log_line!("the game {}", if running { "is running" } else { "ended" });
            if !running {
                emit_game_exited(&app, GameExit::clean());
            }
        }
    });
}

#[cfg(test)]
#[path = "tests/game_lock.rs"]
mod tests;
