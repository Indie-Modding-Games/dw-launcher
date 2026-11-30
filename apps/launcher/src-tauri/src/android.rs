//! Android (docs/architecture/android.md): MainActivity puts the app's folders in the environment
//! before the launcher starts. dwx is in the APK's library folder; the game, when the APK has it,
//! is an activity of the same app that answers the PLAY action.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use jni::objects::{JObject, JString, JValue};
use jni::JNIEnv;

use crate::failure::{code, Failure, Result};
use crate::launch::{self, GraphicsFlags};
use crate::store::Game;

/// The app's private storage (Context.getFilesDir()).
pub const FILES_ENV: &str = "DWE_ANDROID_FILES";
/// The APK's extracted libraries (ApplicationInfo.nativeLibraryDir), the only place programs run from.
pub const LIBS_ENV: &str = "DWE_ANDROID_LIBS";
/// "1" when an activity of the app answers the PLAY action.
pub const GAME_ENV: &str = "DWE_ANDROID_GAME";

pub fn files_dir() -> Option<PathBuf> {
    std::env::var_os(FILES_ENV).map(PathBuf::from)
}

pub fn libs_dir() -> Option<PathBuf> {
    std::env::var_os(LIBS_ENV).map(PathBuf::from)
}

pub fn game_available() -> bool {
    std::env::var_os(GAME_ENV).is_some_and(|value| value == "1")
}

/// A program of the APK: lib<name>.so in the library folder.
pub fn program(name: &str) -> PathBuf {
    libs_dir().unwrap_or_default().join(format!("lib{name}.so"))
}

/// What the launcher reads the disc with: the APK's own dwx, with the APK's version.
pub fn bundled_game() -> Option<Game> {
    Some(Game {
        dir: files_dir()?,
        version: env!("CARGO_PKG_VERSION").to_string(),
        commit: String::new(),
        extractor_version: None,
    })
}

/// Play: the game's activity with the command line the PC launcher gives dwe-game. The graphics
/// steps of the PC launcher, which restart the game as another program, do not apply.
pub fn play(app: &tauri::AppHandle, game: &Game, data: &Path, own_data_folder: bool, graphics: GraphicsFlags, extra: &[String]) -> Result<()> {
    if !game_available() {
        return Err(Failure::new(code::GAME_UNAVAILABLE, ""));
    }
    let command = launch::command(game, data, own_data_folder, graphics, extra);
    let args = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
    start_game(app, args).map_err(|error| Failure::new(code::GAME_FAILED, error))
}

/// Asks MainActivity to start the game's activity with this command line.
fn start_game(app: &tauri::AppHandle, args: Vec<String>) -> std::result::Result<(), String> {
    let started = on_activity(app, move |env, activity| {
        let strings = env.find_class("java/lang/String")?;
        let array = env.new_object_array(args.len() as i32, strings, JObject::null())?;
        for (index, arg) in args.iter().enumerate() {
            let text = env.new_string(arg)?;
            env.set_object_array_element(&array, index as i32, text)?;
        }
        env.call_method(activity, "startGame", "([Ljava/lang/String;)Z", &[JValue::Object(&array)])?.z()
    })?;
    if started { Ok(()) } else { Err("no activity answers the PLAY action".into()) }
}

/// Runs `call` on MainActivity, on Android's main thread, and waits for its answer.
fn on_activity<T: Send + 'static>(
    app: &tauri::AppHandle,
    call: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T> + Send + 'static,
) -> std::result::Result<T, String> {
    use tauri::Manager;
    let window = app.get_webview_window("main").ok_or("no launcher window")?;
    let (sender, receiver) = mpsc::channel();
    window
        .with_webview(move |webview| {
            webview.jni_handle().exec(move |env, activity, _webview| {
                let _ = sender.send(call(env, activity).map_err(|error| error.to_string()));
            })
        })
        .map_err(|error| error.to_string())?;
    receiver
        .recv_timeout(Duration::from_secs(10))
        .map_err(|_| "the launcher's activity did not answer".to_string())?
}

/// The picked document's name and an open file on it (MainActivity's documentName and openDocument).
fn open_document(app: &tauri::AppHandle, uri: &str) -> std::result::Result<(String, File), String> {
    let uri = uri.to_string();
    let (name, fd) = on_activity(app, move |env, activity| {
        let text = JObject::from(env.new_string(&uri)?);
        let name = env.call_method(activity, "documentName", "(Ljava/lang/String;)Ljava/lang/String;", &[JValue::Object(&text)])?.l()?;
        let name: Option<String> = if name.is_null() { None } else { Some(env.get_string(&JString::from(name))?.into()) };
        let fd = env.call_method(activity, "openDocument", "(Ljava/lang/String;)I", &[JValue::Object(&text)])?.i()?;
        Ok((name, fd))
    })?;
    if fd < 0 {
        return Err("the document cannot be opened".into());
    }
    let file = unsafe { File::from_raw_fd(fd) };
    let name = name.and_then(|name| Path::new(&name).file_name().map(|n| n.to_string_lossy().into_owned()));
    Ok((name.unwrap_or_else(|| "disc.bin".into()), file))
}

/// Where the picked disc is copied while it is read.
pub fn disc_dir() -> PathBuf {
    files_dir().unwrap_or_default().join("disc")
}

/// Copies the picked documents into disc_dir() under their own names, so a CUE sheet finds its
/// BIN files, and returns the file to read: the CUE sheet when one was picked.
pub fn copy_disc(
    app: &tauri::AppHandle,
    uris: &[String],
    free: Option<u64>,
    cancel: &AtomicBool,
    progress: impl Fn(f64, u64, u64),
) -> Result<PathBuf> {
    let io = |error: String| Failure::new(code::CANNOT_READ, error);
    let folder = disc_dir();
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(|e| io(e.to_string()))?;
    let mut documents = Vec::new();
    for uri in uris {
        documents.push(open_document(app, uri).map_err(io)?);
    }
    let total: u64 = documents.iter().map(|(_, file)| file.metadata().map(|m| m.len()).unwrap_or(0)).sum();
    if free.is_some_and(|free| free < total + crate::system_check::INSTALL_BYTES) {
        return Err(Failure::new(code::NO_SPACE, folder.display().to_string()));
    }
    let (mut done, mut picked) = (0u64, None);
    let mut buffer = vec![0u8; 1 << 20];
    for (name, mut file) in documents {
        let target = folder.join(&name);
        let mut out = File::create(&target).map_err(|e| io(e.to_string()))?;
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(Failure::new(code::CANCELLED, ""));
            }
            let read = file.read(&mut buffer).map_err(|e| io(e.to_string()))?;
            if read == 0 {
                break;
            }
            out.write_all(&buffer[..read]).map_err(|e| io(e.to_string()))?;
            done += read as u64;
            progress(if total > 0 { done as f64 / total as f64 * 100.0 } else { 0.0 }, done, total);
        }
        let cue = target.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("cue"));
        if picked.is_none() || cue {
            picked = Some(target);
        }
    }
    picked.ok_or_else(|| Failure::new(code::CANCELLED, ""))
}
