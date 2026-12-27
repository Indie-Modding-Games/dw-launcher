use super::Value;

const CRLF: &str = "\r\n";
const LF: &str = "\n";

impl Value {
    pub fn yaml(&self) -> String {
        match self {
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Text(t) => (*t).to_string(),
        }
    }
}

pub fn yaml_entries(values: Vec<(&'static str, Value)>) -> Vec<(&'static str, String)> {
    values.into_iter().map(|(key, value)| (key, value.yaml())).collect()
}

pub fn merge_settings(existing: &str, values: &[(&str, String)]) -> String {
    let mut lines: Vec<String> = existing.split_inclusive('\n').map(str::to_string).collect();
    let newline = if existing.contains(CRLF) { CRLF } else { LF };
    for (key, value) in values {
        let entry = format!("{key}: {value}{newline}");
        match lines.iter().position(|line| is_top_level_key(line, key)) {
            Some(index) => lines[index] = entry,
            None => {
                if let Some(last) = lines.last_mut().filter(|last| !last.ends_with('\n')) {
                    last.push_str(newline);
                }
                lines.push(entry);
            }
        }
    }
    lines.concat()
}

/// The value of a key of the game's flat file; none when it is missing or empty.
pub fn read_setting(text: &str, key: &str) -> Option<String> {
    let line = text.lines().find(|line| is_top_level_key(line, key))?;
    let value = line[key.len() + 1..].trim();
    let value = match value.chars().next() {
        Some(quote @ ('"' | '\'')) => value[1..].split(quote).next().unwrap_or_default(),
        _ => value.split(" #").next().unwrap_or_default().trim_end(),
    };
    (!value.is_empty()).then(|| value.to_string())
}

fn is_top_level_key(line: &str, key: &str) -> bool {
    line.strip_prefix(key).is_some_and(|rest| rest.starts_with(':'))
}
