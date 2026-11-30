use serde::Serialize;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub drag_drop_disc: bool,
    pub disc_from_documents: bool,
    pub launcher_self_replace: bool,
    pub game_package_update: bool,
    pub team_packs: bool,
    pub desktop_requirements: bool,
    pub data_folder_change: bool,
    pub open_logs_folder: bool,
    pub custom_images: bool,
}
