use crate::species::report;
use crate::species::yaml::{parse, write_list, Node};

#[test]
fn block_and_flow_lists_and_nested_maps_are_read() {
    let text = "# head\nformat: 1\nid: sample.pebblemon # the id\nsize: { radius: 90, height: 180 }\ncare:\n  hunger_hours: [7, 12]\n  view: { x: 600 }\nrequires: [a.b, 'c.d']\nlevel: 4\n";
    let root = parse(text);
    assert_eq!(root.text_of("id"), Some("sample.pebblemon"));
    assert_eq!(root.texts_of("requires"), ["a.b", "c.d"]);
    assert_eq!(root.get("care").and_then(|c| c.get("view")).and_then(|v| v.text_of("x")), Some("600"));
    assert_eq!(root.get("size").and_then(|s| s.text_of("height")), Some("180"));
    assert_eq!(root.text_of("level"), Some("4"), "a key after a nested block");
    let block = parse("enabled:\n- a.b\n- c.d\nother:\n  - e.f\n");
    assert_eq!(block.texts_of("enabled"), ["a.b", "c.d"]);
    assert_eq!(block.texts_of("other"), ["e.f"]);
    assert!(parse("enabled: []\n").texts_of("enabled").is_empty());
    assert_eq!(parse(""), Node::Map(Vec::new()));
}

#[test]
fn quoted_scalars_keep_colons_hashes_and_escapes() {
    let root = parse("name: \"Pebble: #1\"\nwhy: 'it''s off'\nline: \"a\\nb \\\"q\\\" \\u00f1\"\n");
    assert_eq!(root.text_of("name"), Some("Pebble: #1"));
    assert_eq!(root.text_of("why"), Some("it's off"));
    assert_eq!(root.text_of("line"), Some("a\nb \"q\" ñ"));
}

#[test]
fn the_written_list_reads_back() {
    let ids = vec!["a.b".to_string(), "c.d".to_string()];
    assert_eq!(parse(&write_list("enabled", &ids)).texts_of("enabled"), ids);
    assert_eq!(write_list("enabled", &[]), "enabled: []\n");
}

#[test]
fn the_games_load_report_is_read() {
    let text = "format: 1\nnotes:\n- kind: pruned\n  what: \"sample.pebblemon > other.mon\"\n  why: \"other.mon is not installed\"\n- kind: conflict\n  what: 'x.y'\n  why: \"two: edges\"\n";
    let notes = report::parse(text).notes;
    assert_eq!(notes.len(), 2);
    assert_eq!((notes[0].kind.as_str(), notes[0].what.as_str()), ("pruned", "sample.pebblemon > other.mon"));
    assert_eq!(notes[1].why, "two: edges");
    assert!(report::parse("format: 1\nnotes: []\n").notes.is_empty());
}

#[test]
fn the_format_2_report_names_the_reference_its_plan_b_and_the_essentials() {
    let text = "format: 2\nnotes:\n- reference: mod\n  kind: disabled\n  what: \"broken\"\n  why: \"bad yaml\"\n  fallback: \"the mod is off\"\nessentials:\n- what: \"agum\"\n  why: \"rules original\"\n- what: \"fan:rockmon\"\n  why: \"story\"\n";
    let read = report::parse(text);
    assert_eq!((read.notes[0].reference.as_str(), read.notes[0].fallback.as_str()), ("mod", "the mod is off"));
    assert_eq!(read.essentials, ["agum", "fan:rockmon"]);
    assert_eq!(report::species_folder_id("fan:rockmon"), "fan.rockmon");
}
