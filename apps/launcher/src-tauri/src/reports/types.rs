use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Report {
    pub name: String,
    pub created: String,
    pub bytes: u64,
    pub files: u32,
}
