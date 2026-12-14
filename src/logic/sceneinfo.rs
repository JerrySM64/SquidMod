use anyhow::Result;
use crate::ProcessMemory;
use crate::id::get_scene_mode_name;

#[derive(Debug, Clone, Default)]
pub struct SceneRecord {
    pub current_scene_id: u32,
    pub scene_info_id: u32,
    pub last_scene_id: u32,
    pub next_scene_id: u32,
    pub current_mode: String,
    pub current_mode_id: i32,
}

pub fn fetch_scene_info(pm: &ProcessMemory) -> Result<SceneRecord> {
    let base_addr = pm.read_u32(0x101E6770)?;
    let mode_base_addr = pm.read_u32(0x101DCED0).unwrap_or(0);
    let mut current_mode = "Unknown".to_string();
    let mut current_mode_id = -1;

    if base_addr == 0 {
        return Ok(SceneRecord {
            current_scene_id: 0,
            scene_info_id: 0,
            last_scene_id: 0,
            next_scene_id: 0,
            current_mode,
            current_mode_id,
        });
    }

    let current_scene_id = pm.read_u32((base_addr as u64) + 0x15C).unwrap_or(0);

    if mode_base_addr != 0
        && current_scene_id < 64
        && let Ok(mode_id) = pm.read_u32((mode_base_addr as u64) + 0x18 + (current_scene_id as u64) * 4) {
            current_mode_id = mode_id as i32;
            current_mode = get_scene_mode_name(current_mode_id).to_string();
        }

    let scene_info_id = pm.read_u32((base_addr as u64) + 0x160).unwrap_or(0);
    let last_scene_id = pm.read_u32((base_addr as u64) + 0x164).unwrap_or(0);
    let next_scene_id = pm.read_u32((base_addr as u64) + 0x168).unwrap_or(0);

    Ok(SceneRecord {
        current_scene_id,
        scene_info_id,
        last_scene_id,
        next_scene_id,
        current_mode,
        current_mode_id,
    })
}
