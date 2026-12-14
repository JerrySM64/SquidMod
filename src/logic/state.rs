use crate::ProcessMemory;
use crate::logic::config::{ConnectionMode, NetworkMode};
use crate::logic::matchinfo::MatchRecord;
use crate::logic::playerinfo::PlayerRecord;
use crate::logic::sceneinfo::SceneRecord;
use gtk4 as gtk;
use libadwaita as adw;

pub struct AppState {
    pub connection_mode: ConnectionMode,
    pub wiiu_ip: String,
    pub players: Vec<PlayerRecord>,
    pub session_id: Option<u32>,
    pub fetched_at: String,
    pub match_info_data: Option<MatchRecord>,
    pub match_info_auto_update: bool,
    pub scene_info_data: Option<SceneRecord>,
    pub scene_info_auto_update: bool,
    pub memory_viewer_address: u64,
    pub memory_viewer_auto_update: bool,
    pub content_stack: Option<gtk::Stack>,
    pub sidebar_list: Option<gtk::ListBox>,
    pub content_title: Option<adw::WindowTitle>,
    pub memory_viewer_tabs: Option<adw::InlineViewSwitcher>,
    pub engine_state: std::sync::Arc<std::sync::Mutex<EngineState>>,
    pub network_mode: NetworkMode,
    pub check_for_updates: bool,
}

pub struct EngineState {
    pub pmem: Option<ProcessMemory>,
}
