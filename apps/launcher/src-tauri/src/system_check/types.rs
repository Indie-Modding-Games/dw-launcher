use serde::Serialize;
use std::ffi::OsString;

use crate::diagnosis::{Advice, Diagnosis, Meanwhile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProbeResult {
    Ok,
    NoVulkan,
    NoDevice,
    Unsuitable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gpu {
    pub name: String,
    pub vendor_id: u32,
    pub kind: String,
    pub api: String,
    pub driver: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Probe {
    pub result: ProbeResult,
    pub detail: String,
    pub devices: u32,
    pub gpu: Option<Gpu>,
    pub compatible: bool,
    pub diagnosis: Option<Diagnosis>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Graphics {
    Hardware,
    Compatible,
    Software,
    Fallback,
    Blocked,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

#[derive(Debug, Clone, Serialize)]
pub struct GraphicsCheck {
    pub graphics: Graphics,
    pub gpu: Option<Gpu>,
    pub vendor: Vendor,
    pub reason: Option<ProbeResult>,
    pub detail: String,
    pub compat_rescues: bool,
    #[serde(skip)]
    pub env: Vec<(OsString, OsString)>,
    pub advice: Vec<Advice>,
    pub meanwhile: Option<Meanwhile>,
    pub report: String,
    #[serde(skip)]
    pub diagnosis: Option<Diagnosis>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Space {
    pub folder: String,
    pub free: Option<u64>,
    pub install_needed: u64,
    pub play_needed: u64,
    pub install_ok: bool,
    pub play_ok: bool,
}
