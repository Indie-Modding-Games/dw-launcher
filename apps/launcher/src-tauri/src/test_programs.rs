use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const WRITE_EXECUTABLE: &str = "cat > \"$1\" && chmod 755 \"$1\"";

// A file this process opened for writing can be inherited by a child another test thread forks at the same moment;
// exec'ing it then fails with "text file busy". A shell writes the script instead, so this process never holds it open.
pub fn write_script(path: &Path, script: &str) {
    let mut writer = Command::new("sh").args(["-c", WRITE_EXECUTABLE, "sh"]).arg(path).stdin(Stdio::piped()).spawn().unwrap();
    writer.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    assert!(writer.wait().unwrap().success(), "cannot write {}", path.display());
}
