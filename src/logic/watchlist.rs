use crate::ProcessMemory;
use crate::logic::config::ConnectionMode;
use crate::platforms::wiiu::{cemu_to_wiiu_address, wiiu_to_cemu_address};
use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WatchEntry {
    pub name: String,
    pub chain: Vec<u64>,
}

impl WatchEntry {
    pub fn new(name: &str, text: &str, mode: ConnectionMode) -> Result<Self, String> {
        let mut chain = parse_chain(text)?;
        if mode == ConnectionMode::WiiU {
            chain[0] = wiiu_to_cemu_address(chain[0]);
        }
        Ok(Self {
            name: name.trim().to_string(),
            chain,
        })
    }

    pub fn chain_text(&self, mode: ConnectionMode) -> String {
        let mut chain = self.chain.clone();
        if mode == ConnectionMode::WiiU {
            chain[0] = cemu_to_wiiu_address(chain[0]);
        }
        format_chain(&chain)
    }

    pub fn resolve(&self, pm: &ProcessMemory) -> Result<(u64, u32)> {
        let addr = pm.read_pointer_chain(&self.chain)?;
        let value = pm.read_u32(addr)?;
        Ok((addr, value))
    }
}

pub fn mode_label(mode: ConnectionMode) -> &'static str {
    match mode {
        ConnectionMode::Cemu => "Cemu",
        ConnectionMode::WiiU => "Wii U",
    }
}

pub fn display_address(addr: u64, mode: ConnectionMode) -> u64 {
    match mode {
        ConnectionMode::Cemu => addr,
        ConnectionMode::WiiU => cemu_to_wiiu_address(addr),
    }
}

pub fn parse_chain(text: &str) -> Result<Vec<u64>, String> {
    let clean = text.replace(['[', ']'], "");
    if clean.trim().is_empty() {
        return Err("Empty pointer chain".into());
    }
    clean
        .split('+')
        .map(|part| {
            let part = part.trim();
            let hex = part
                .strip_prefix("0x")
                .or_else(|| part.strip_prefix("0X"))
                .unwrap_or(part);
            u64::from_str_radix(hex, 16).map_err(|_| format!("Invalid offset \"{part}\""))
        })
        .collect()
}

pub fn format_chain(chain: &[u64]) -> String {
    let Some((base, offsets)) = chain.split_first() else {
        return String::new();
    };
    let mut text = format!("0x{base:08X}");
    for offset in offsets {
        text = format!("[{text}] + 0x{offset:X}");
    }
    text
}

fn watchlist_path() -> Option<PathBuf> {
    ProjectDirs::from("dev", "jerrysm64", "squidmod")
        .map(|dirs| dirs.config_dir().join("watchlist.json"))
}

pub fn load_watchlist() -> Vec<WatchEntry> {
    watchlist_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<Vec<WatchEntry>>(&text).ok())
        .map(|entries| entries.into_iter().filter(|e| !e.chain.is_empty()).collect())
        .unwrap_or_default()
}

pub fn save_watchlist(entries: &[WatchEntry]) {
    if let Some(path) = watchlist_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(entries) {
            let _ = fs::write(path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bracketed_and_plain_chains() {
        assert_eq!(parse_chain("[0x101E6770] + 0x15C").unwrap(), vec![0x101E6770, 0x15C]);
        assert_eq!(parse_chain("[[101E6770]+15c]+0X8").unwrap(), vec![0x101E6770, 0x15C, 0x8]);
        assert_eq!(parse_chain("0x10000000").unwrap(), vec![0x10000000]);
        assert!(parse_chain("").is_err());
        assert!(parse_chain("[0x1000] + ").is_err());
        assert!(parse_chain("[0x1000] + zz").is_err());
    }

    #[test]
    fn formats_nested_chain() {
        assert_eq!(format_chain(&[0x101E6770]), "0x101E6770");
        assert_eq!(format_chain(&[0x101E6770, 0x15C, 0x8]), "[[0x101E6770] + 0x15C] + 0x8");
    }

    #[test]
    fn converts_base_between_cemu_and_wiiu() {
        let e = WatchEntry::new("Test", "[0x101E6770] + 0x15C", ConnectionMode::Cemu).unwrap();
        assert_eq!(e.chain, vec![0x101E6770, 0x15C]);
        assert_eq!(e.chain_text(ConnectionMode::WiiU), "[0x106E9770] + 0x15C");
        assert_eq!(e.chain_text(ConnectionMode::Cemu), "[0x101E6770] + 0x15C");

        let w = WatchEntry::new("Test", "[0x106E9770] + 0x15C", ConnectionMode::WiiU).unwrap();
        assert_eq!(w.chain, e.chain);
    }

    #[test]
    fn heap_addresses_are_not_shifted() {
        let e = WatchEntry::new("Heap", "0x30000000", ConnectionMode::WiiU).unwrap();
        assert_eq!(e.chain, vec![0x30000000]);
        assert_eq!(e.chain_text(ConnectionMode::WiiU), "0x30000000");
    }
}
