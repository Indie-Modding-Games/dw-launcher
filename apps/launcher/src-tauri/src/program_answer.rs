//! Runs one of the game package's programs for a short answer on its output (the system check, the
//! flags the game takes): no window, outside the AppImage's folders, stopped when it takes too long.

use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::system_check::outside_appimage;

const POLL: Duration = Duration::from_millis(50);
const ERRORS_BYTES: u64 = 64 * 1024;

pub struct Answer {
    pub status: ExitStatus,
    pub output: String,
    pub errors: String,
}

pub enum Unanswered {
    NotStarted(std::io::Error),
    TimedOut,
}

/// The program with its arguments, started from its own folder.
pub fn command(program: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.args(args);
    outside_appimage(&mut command);
    if let Some(dir) = program.parent() {
        command.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

pub fn ask(mut command: Command, timeout: Duration) -> Result<Answer, Unanswered> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(Unanswered::NotStarted)?;
    let start = Instant::now();
    let mut stderr = child.stderr.take();
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(pipe) = stderr.as_mut() {
            let _ = pipe.take(ERRORS_BYTES).read_to_string(&mut text);
        }
        text
    });
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < timeout => std::thread::sleep(POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Unanswered::TimedOut);
            }
        }
    };
    let mut output = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut output);
    }
    Ok(Answer { status, output, errors: errors.join().unwrap_or_default() })
}
