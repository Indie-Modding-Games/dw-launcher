use std::path::Path;

/// Folders whose next part is the player's name.
const HOMES: [&str; 5] = ["\\Users\\", "\\\\Users\\\\", "/Users/", "/home/", "/run/user/"];
const ENDS: [char; 9] = ['\\', '/', '"', '\'', '<', '>', '|', '\n', '\r'];

/// Takes out what says who the player is: the names in the home folders, where they keep the game, keys and tokens.
/// The server does it again.
pub fn scrub(text: &str, data: &Path) -> String {
    let data = data.to_string_lossy();
    let mut text = crate::log::redact(text);
    if data.len() > 3 {
        text = text.replace(data.as_ref(), "<data>").replace(&data.replace('\\', "/"), "<data>");
    }
    HOMES.iter().fold(text, |text, home| hide_names(&text, home))
}

fn hide_names(text: &str, home: &str) -> String {
    let mut parts = text.split(home);
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let name = part.find(ENDS).unwrap_or(part.len());
        // A name at the end of a line may be followed by words.
        let name = if part[name..].starts_with(['\\', '/']) { name } else { part[..name].find(' ').unwrap_or(name) };
        out.push_str(home);
        out.push_str("<user>");
        out.push_str(&part[name..]);
    }
    out
}
