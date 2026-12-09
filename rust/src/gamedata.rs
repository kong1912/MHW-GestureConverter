//! Game files the app builds on, built into the exe (see src/data/README.md). Read once, on first use.
use crate::skel::HBone;
use std::sync::OnceLock;

pub struct GameData {
    /// vanilla gesture files in `gui::FILES` order: co00_06, co00_07, co00_03
    pub lmt: [&'static [u8]; 3],
    /// the palico's gesture moves (otomo_05): the palico's answer to each hunter gesture
    pub otomo: &'static [u8],
    /// the palico model for the preview (otomo000 + its colour textures)
    pub palico: &'static [u8],
    /// the game's face expressions
    pub face: &'static [u8],
    /// hunter skeleton from the female body model pl119 (ids, parents, rest offsets)
    pub hunter: Vec<HBone>,
    /// preview models (path inside the chunk -> data): 0 = the Admiral (npc019), 1 = the Handler (npc026)
    pub npc: [Vec<(String, Vec<u8>)>; 2],
    /// player prop sound event list and bank list
    pub wwev: &'static [u8],
    pub wwbk: &'static [u8],
}

static DATA: OnceLock<GameData> = OnceLock::new();

pub fn get() -> &'static GameData {
    DATA.get_or_init(|| GameData {
        lmt: [include_bytes!("data/vanilla_co00_06.lmt"), include_bytes!("data/vanilla_co00_07.lmt"), include_bytes!("data/vanilla_co00_03.lmt")],
        otomo: include_bytes!("data/vanilla_otomo_05.lmt"),
        palico: include_bytes!("data/palico.zip"),
        face: include_bytes!("data/pl_face.lmt"),
        hunter: hunter(include_bytes!("data/hunter_skeleton.bin")),
        npc: [crate::zipw::read_zip(include_bytes!("data/admiral.zip")).expect("built-in Admiral"), crate::zipw::read_zip(include_bytes!("data/handler.zip")).expect("built-in Handler")],
        wwev: include_bytes!("data/pl_prop_cmn_snd_ev.wwev"),
        wwbk: include_bytes!("data/pl_prop_cmn_snd_bk.wwbk"),
    })
}

/// hunter_skeleton.bin: 16 bytes a bone (i16 id, i16 parent or -1, 3 x f32 rest offset)
fn hunter(d: &[u8]) -> Vec<HBone> {
    d.chunks_exact(16).map(|c| {
        let id = i16::from_le_bytes([c[0], c[1]]) as i32; let p = i16::from_le_bytes([c[2], c[3]]);
        let f = |o: usize| f32::from_le_bytes(c[o..o + 4].try_into().unwrap()) as f64;
        HBone { id, parent: if p < 0 { None } else { Some(p as usize) }, off: [f(4), f(8), f(12)] }
    }).collect()
}
