/// The part of YAML the species files use: block mappings and sequences, flow `[...]` and `{...}`
/// on one line, plain, single- and double-quoted scalars, folded over several lines too, and comments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Scalar(String),
    List(Vec<Node>),
    Map(Vec<(String, Node)>),
}

impl Node {
    pub fn get(&self, key: &str) -> Option<&Node> {
        match self {
            Node::Map(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Node::Scalar(text) => Some(text),
            _ => None,
        }
    }

    pub fn text_of(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Node::text)
    }

    pub fn items(&self) -> &[Node] {
        match self {
            Node::List(items) => items,
            _ => &[],
        }
    }

    /// The scalars of the list under `key`; nothing when there is none.
    pub fn texts_of(&self, key: &str) -> Vec<String> {
        self.get(key).map_or(&[][..], Node::items).iter().filter_map(Node::text).map(str::to_string).collect()
    }
}

struct Line {
    indent: usize,
    text: String,
}

pub fn parse(text: &str) -> Node {
    let mut lines: Vec<Line> = text
        .lines()
        .map(|raw| without_comment(raw).trim_end().to_string())
        .filter(|line| !line.trim().is_empty() && line.trim() != "---")
        .map(|line| Line { indent: line.len() - line.trim_start().len(), text: line.trim_start().to_string() })
        .collect();
    let mut at = 0;
    match lines.first().map(|l| l.indent) {
        Some(indent) => block(&mut lines, &mut at, indent),
        None => Node::Map(Vec::new()),
    }
}

/// The characters of `text` outside quotes, with their byte index.
fn unquoted(text: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut quote = None;
    text.char_indices().filter(move |&(_, c)| match quote {
        Some(q) => {
            if c == q {
                quote = None;
            }
            false
        }
        None if c == '"' || c == '\'' => {
            quote = Some(c);
            false
        }
        None => true,
    })
}

fn without_comment(line: &str) -> &str {
    let hash = unquoted(line).find(|&(i, c)| c == '#' && (i == 0 || line[..i].ends_with(char::is_whitespace)));
    hash.map_or(line, |(i, _)| &line[..i])
}

fn is_item(text: &str) -> bool {
    text == "-" || text.starts_with("- ")
}

fn block(lines: &mut [Line], at: &mut usize, indent: usize) -> Node {
    if lines.get(*at).is_some_and(|l| is_item(&l.text)) {
        list(lines, at, indent)
    } else {
        map(lines, at, indent)
    }
}

fn nested(lines: &mut [Line], at: &mut usize, indent: usize) -> Node {
    match lines.get(*at) {
        Some(next) if next.indent > indent => block(lines, at, next.indent),
        Some(next) if next.indent == indent && is_item(&next.text) => list(lines, at, indent),
        _ => Node::Scalar(String::new()),
    }
}

fn list(lines: &mut [Line], at: &mut usize, indent: usize) -> Node {
    let mut items = Vec::new();
    while let Some(line) = lines.get_mut(*at).filter(|l| l.indent == indent && is_item(&l.text)) {
        let rest = line.text[1..].trim_start().to_string();
        if rest.is_empty() {
            *at += 1;
            items.push(nested(lines, at, indent));
        } else if key_value(&rest).is_some() {
            // "- key: value" opens a mapping whose keys line up with that first key.
            line.indent = indent + (line.text.len() - rest.len());
            line.text = rest;
            let inner = line.indent;
            items.push(map(lines, at, inner));
        } else {
            *at += 1;
            items.push(inline(&rest));
        }
    }
    Node::List(items)
}

fn map(lines: &mut [Line], at: &mut usize, indent: usize) -> Node {
    let mut entries = Vec::new();
    while let Some(line) = lines.get(*at).filter(|l| l.indent == indent && !is_item(&l.text)) {
        let Some((key, value)) = key_value(&line.text) else { break };
        let (key, value) = (unquote(key), value.to_string());
        *at += 1;
        let node = if value.is_empty() { nested(lines, at, indent) } else { inline(&folded(value, lines, at, indent)) };
        entries.push((key, node));
    }
    Node::Map(entries)
}

/// `value` with the deeper lines that go on with it. A `\\` at the end of a quoted line joins it to the next one.
fn folded(mut value: String, lines: &[Line], at: &mut usize, indent: usize) -> String {
    while let Some(next) = lines.get(*at).filter(|next| next.indent > indent) {
        match value.strip_suffix('\\').filter(|_| value.starts_with('"')) {
            Some(joined) => value = joined.to_string(),
            None => value.push(' '),
        }
        value += &next.text;
        *at += 1;
    }
    value
}

fn key_value(text: &str) -> Option<(&str, &str)> {
    let ends_key = |i: usize| text[i + 1..].is_empty() || text[i + 1..].starts_with(' ');
    let (colon, _) = unquoted(text).take_while(|&(_, c)| c != '[' && c != '{').find(|&(i, c)| c == ':' && ends_key(i))?;
    Some((text[..colon].trim(), text[colon + 1..].trim()))
}

fn inline(text: &str) -> Node {
    let text = text.trim();
    if let Some(inner) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
        return Node::List(split_flow(inner).into_iter().map(inline).collect());
    }
    if let Some(inner) = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
        let entries = split_flow(inner).into_iter().filter_map(|part| key_value(part).map(|(k, v)| (unquote(k), inline(v))));
        return Node::Map(entries.collect());
    }
    Node::Scalar(unquote(text))
}

fn split_flow(text: &str) -> Vec<&str> {
    let mut depth = 0usize;
    let commas = unquoted(text).filter(|&(_, c)| {
        match c {
            '[' | '{' => depth += 1,
            ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ',' && depth == 0
    });
    let mut parts = Vec::new();
    let mut start = 0;
    for (comma, _) in commas {
        parts.push(text[start..comma].trim());
        start = comma + 1;
    }
    parts.push(text[start..].trim());
    parts.into_iter().filter(|p| !p.is_empty()).collect()
}

fn unquote(text: &str) -> String {
    if let Some(inner) = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
        return inner.replace("''", "'");
    }
    let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
        return text.to_string();
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('u') => out.extend(u32::from_str_radix(&chars.by_ref().take(4).collect::<String>(), 16).ok().and_then(char::from_u32)),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

/// A YAML list of plain scalars under `key`, one item per line (`key: []` when empty).
pub fn write_list(key: &str, items: &[String]) -> String {
    if items.is_empty() {
        return format!("{key}: []\n");
    }
    items.iter().fold(format!("{key}:\n"), |text, item| text + "- " + item + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_folded_over_several_lines_does_not_hide_what_comes_after_it() {
        let read = parse("name:\n  en: A long\n    name\n  es: \"Un nombre\\\n    \\ largo\"\n  ca: 'Un\n    nom'\nversion: 1.0.0\n");
        let name = read.get("name").unwrap();
        assert_eq!((name.text_of("en"), name.text_of("es"), name.text_of("ca")), (Some("A long name"), Some("Un nombre largo"), Some("Un nom")));
        assert_eq!(read.text_of("version"), Some("1.0.0"));
    }
}
