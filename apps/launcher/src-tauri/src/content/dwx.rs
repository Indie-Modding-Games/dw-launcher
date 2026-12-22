use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    pub percent: u8,
    pub step: String,
}

/// A line of dwx extract --progress or dwx cook-pak --progress: "progress <percent> <step>".
pub fn parse_progress(line: &str) -> Option<Progress> {
    let rest = line.strip_prefix("progress ")?;
    let (percent, step) = rest.split_once(' ')?;
    let percent: u8 = percent.parse().ok()?;
    let step = step.trim();
    (percent <= 100 && !step.is_empty()).then(|| Progress { percent, step: step.to_string() })
}

/// The most lines of dwx's output a failure message carries.
pub(super) const ERROR_LINES: usize = 20;
/// The most lines of dwx's output the log keeps of a failure.
pub(super) const LOGGED_LINES: usize = 60;

/// dwx's lines that are not progress.
pub(super) fn said(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).filter(|l| parse_progress(l).is_none()).collect()
}

/// What dwx said last about a failure: its last line starting with "dwx: ", without that, and the
/// indented lines after it ("  <file>: <why>"; its report on the other stream may come between
/// them); with no such line, its last lines that are not progress (a program that crashed says
/// nothing of its own). At most ERROR_LINES lines.
pub fn dwx_error(lines: &[String]) -> String {
    let said = said(lines);
    let tail: Vec<&str> = match said.iter().rposition(|l| l.starts_with("dwx: ")) {
        Some(at) => {
            let first = said[at].strip_prefix("dwx: ").unwrap_or_default();
            std::iter::once(first)
                .chain(said[at + 1..].iter().copied().filter(|l| l.starts_with([' ', '\t'])))
                .collect()
        }
        None => {
            let shown: Vec<&str> = said.iter().copied().filter(|l| !l.trim().is_empty()).collect();
            shown[shown.len().saturating_sub(ERROR_LINES)..].to_vec()
        }
    };
    let mut text = tail.iter().take(ERROR_LINES).copied().collect::<Vec<_>>().join("\n");
    if tail.len() > ERROR_LINES {
        text.push_str(&format!("\n  … {} more", tail.len() - ERROR_LINES));
    }
    text
}

/// Writes how dwx ended and its last lines that are not progress to the log, for a failure.
pub(super) fn log_dwx_output(exit: Option<i32>, lines: &[String]) {
    let said = said(lines);
    let tail = &said[said.len().saturating_sub(LOGGED_LINES)..];
    // A crash on Windows ends with an NTSTATUS code, read in hexadecimal (0xC0000005...).
    let exit = exit.map_or_else(|| "no exit code".to_string(), |code| format!("exit code {code} ({:#x})", code as u32));
    log_line!("dwx ended with {exit}; its last {} lines:\n{}", tail.len(), tail.join("\n"));
}

/// The game a disc is, as dwx identify names it in its third word: none is the first game's disc, `duel` the
/// card game's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscGame {
    Base,
    Cards,
}

impl DiscGame {
    /// dwx identify's third word; a word this launcher does not know is no game it can install.
    pub fn named(word: Option<&str>) -> Option<Self> {
        match word {
            None => Some(DiscGame::Base),
            Some("duel") => Some(DiscGame::Cards),
            Some(_) => None,
        }
    }

    /// The pack folder dwx extract writes for this disc, and the archive it is cooked into.
    pub fn pack(self) -> (&'static str, &'static str) {
        match self {
            DiscGame::Base => (BASE_PACK, BASE_ARCHIVE),
            DiscGame::Cards => (CARD_PACK, CARD_ARCHIVE),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Identity {
    Supported(String, DiscGame),
    OtherVersion(String),
    Unknown,
}

impl Identity {
    pub fn into_result(self) -> Result<(String, DiscGame)> {
        match self {
            Identity::Supported(version, game) => Ok((version, game)),
            Identity::OtherVersion(version) => Err(Failure::new(code::OTHER_REGION, version)),
            Identity::Unknown => Err(Failure::new(code::NOT_THE_GAME, "")),
        }
    }
}

/// dwx identify's answer from its exit code and output: "<kind> <version> [<game>]".
pub fn read_identity(exit_code: Option<i32>, lines: &[String]) -> Result<Identity> {
    let said = lines
        .iter()
        .rev()
        .find(|l| l.starts_with("supported ") || l.starts_with("other-version ") || l.starts_with("unknown "));
    let mut words = said.map(|l| l.split_whitespace().skip(1)).into_iter().flatten();
    let version = words.next().unwrap_or_default().to_string();
    let game = DiscGame::named(words.next());
    match (exit_code, game) {
        (Some(0), Some(game)) => Ok(Identity::Supported(version, game)),
        (Some(0) | Some(1), _) => Ok(Identity::Unknown),
        (Some(3), _) => Ok(Identity::OtherVersion(version)),
        _ => {
            log_dwx_output(exit_code, lines);
            Err(Failure::new(code::CANNOT_READ, dwx_error(lines)))
        }
    }
}

/// Runs a program, handing every line it writes (either stream) to on_line, until it ends or
/// cancel is set (then it is killed). Returns its exit code and lines.
pub fn run_lines(
    mut command: Command,
    cancel: &AtomicBool,
    mut on_line: impl FnMut(&str),
) -> Result<(Option<i32>, Vec<String>)> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|e| Failure::new(code::NO_GAME, e.to_string()))?;
    let (sender, receiver) = mpsc::channel::<String>();
    let mut readers = Vec::new();
    for stream in [child.stdout.take().map(|s| Box::new(s) as Box<dyn std::io::Read + Send>),
                   child.stderr.take().map(|s| Box::new(s) as Box<dyn std::io::Read + Send>)]
        .into_iter()
        .flatten()
    {
        let sender = sender.clone();
        readers.push(std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(std::result::Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        }));
    }
    drop(sender);
    let mut lines = Vec::new();
    loop {
        match receiver.recv_timeout(Duration::from_millis(100)) {
            Ok(line) => {
                on_line(&line);
                lines.push(line);
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Failure::cancelled());
        }
    }
    let status = child.wait()?;
    for reader in readers {
        let _ = reader.join();
    }
    stop_if_cancelled(cancel)?;
    Ok((status.code(), lines))
}

pub fn identify(dwx: &Path, image: &Path, cancel: &AtomicBool) -> Result<Identity> {
    log_line!("identifying {}", image.display());
    let mut command = Command::new(dwx);
    command.arg("identify").arg(image);
    let (exit, lines) = run_lines(command, cancel, |_| {})?;
    read_identity(exit, &lines)
}

/// The game of a disc dwx can read; a failure for any other.
pub fn identify_supported(dwx: &Path, image: &Path, cancel: &AtomicBool) -> Result<DiscGame> {
    let (version, game) = identify(dwx, image, cancel)?.into_result()?;
    log_line!("the disc is the supported release ({version}, {game:?})");
    Ok(game)
}

/// Whether the game's dwx cooks a pack into an archive (dwx cook-pak). Its usage, which it prints
/// when run without a command, names every command; a game older than base.pak has none.
pub fn dwx_cooks_archives(dwx: &Path) -> bool {
    let needle = format!("dwx {COOK_PAK} ");
    run_lines(Command::new(dwx), &AtomicBool::new(false), |_| {})
        .is_ok_and(|(_, lines)| lines.iter().any(|line| line.trim_start().starts_with(&needle)))
}

/// Runs dwx cook-pak --progress on a pack folder into an archive, handing on its progress.
pub(super) fn cook_pak(
    dwx: &Path,
    pack: &Path,
    archive: &Path,
    cancel: &AtomicBool,
    failure: &'static str,
    mut on_progress: impl FnMut(Progress),
) -> Result<()> {
    log_line!("cooking {} into {}", pack.display(), archive.display());
    let mut command = Command::new(dwx);
    command.arg(COOK_PAK).arg(pack).arg("-o").arg(archive).arg("--progress");
    let (exit, lines) = run_lines(command, cancel, |line| {
        if let Some(progress) = parse_progress(line) {
            on_progress(progress);
        }
    })?;
    if exit != Some(0) {
        log_dwx_output(exit, &lines);
        return Err(Failure::new(failure, dwx_error(&lines)));
    }
    Ok(())
}

