use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameApp {
    pub installed: bool,
    pub version_name: Option<String>,
    pub version_code: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub extractor_version: Option<i32>,
    pub ui_addons: Option<String>,
}

pub struct PickedFile {
    pub file: std::fs::File,
    pub name: String,
    pub size: Option<u64>,
}

#[derive(Deserialize)]
pub(super) struct Opened {
    pub fd: i32,
    pub name: Option<String>,
    pub size: Option<u64>,
}

#[derive(Deserialize)]
pub(super) struct Declared {
    pub version: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ReturnedFrom {
    pub from_game: bool,
}

#[derive(Serialize)]
pub(super) struct PickedArgs<'a> {
    pub uri: &'a str,
}

#[derive(Serialize)]
pub(super) struct ShareArgs<'a> {
    pub path: std::borrow::Cow<'a, str>,
    pub mime: &'a str,
    pub title: Option<&'a str>,
}

#[derive(Serialize)]
pub(super) struct LaunchArgs<'a> {
    pub args: &'a [String],
}
