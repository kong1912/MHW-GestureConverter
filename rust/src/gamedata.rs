//! Game files the app needs, taken from the player's own unpacked game (chunk folder). The exe ships none of them.
//! The first start copies the few files it needs (about 50 MB) to a cache folder, so the chunk can be deleted afterwards.
use crate::skel::HBone;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub struct GameData {
    /// vanilla gesture files in `gui::FILES` order: co00_06, co00_07, co00_03
    pub lmt: [Vec<u8>; 3],
    /// the game's face expressions
    pub face: Vec<u8>,
    /// hunter skeleton from the female body model
    pub hunter: Vec<HBone>,
    /// preview models (name inside the chunk -> data): 0 = the Admiral (npc019), 1 = the Handler (npc026)
    pub npc: [Vec<(String, Vec<u8>)>; 2],
    /// player prop sound event list and bank list
    pub wwev: Vec<u8>,
    pub wwbk: Vec<u8>,
}

const LMTS: [&str; 3] = ["hm/common/mot/co00_06/co00_06.lmt", "hm/common/mot/co00_07/co00_07.lmt", "hm/common/mot/co00_03/co00_03.lmt"];
const FACE: &str = "pl/common/face_mot/pl_face.lmt";
const BODY: &str = "pl/f_equip/pl119_0000/body/mod/f_body119_0000.mod3";
const WWEV: &str = "sound/pl/pl_prop_cmn_snd_ev.wwev";
const WWBK: &str = "sound/pl/pl_prop_cmn_snd_bk.wwbk";
const NPCS: [&str; 2] = ["npc019", "npc026"];

static DATA: OnceLock<GameData> = OnceLock::new();

/// the loaded game files (load() or import() ran at start)
pub fn get() -> &'static GameData {
    DATA.get().expect("game files not loaded: run MotionConverter.exe once and pick your unpacked chunk folder (or MotionConverter.exe --chunk <folder>)")
}
pub fn ready() -> bool { DATA.get().is_some() }

/// where the copied game files live: <MOTIONCONVERTER_HOME>/gamedata when set (tests), else %APPDATA%\MotionConverter\gamedata
pub fn cache_dir() -> PathBuf {
    if let Ok(v) = std::env::var("MOTIONCONVERTER_HOME") { if !v.is_empty() { return PathBuf::from(v).join("gamedata"); } }
    match std::env::var_os("APPDATA") {
        Some(a) => PathBuf::from(a).join("MotionConverter").join("gamedata"),
        None => std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.join("work").join("gamedata"))).unwrap_or_else(|| "gamedata".into()),
    }
}

/// load the copied files; Err when they are not there yet (first start) or damaged
pub fn load() -> Result<(), String> {
    if ready() { return Ok(()); }
    let d = read_from(&cache_dir())?;
    let _ = DATA.set(d);
    Ok(())
}

/// copy the files from an unpacked chunk folder (the folder itself, or one above/below it), then load them
pub fn import(picked: &Path) -> Result<(), String> {
    let root = find_root(picked).ok_or_else(|| format!(
        "{} is not an unpacked chunk folder: it needs hm\\common\\mot and pl\\common\\face_mot inside. Unpack the game's chunk files with WorldChunkTool first.",
        picked.display()))?;
    let mut rels: Vec<String> = LMTS.iter().chain([FACE, BODY, WWEV, WWBK].iter()).map(|s| s.to_string()).collect();
    for n in NPCS { rels.extend(npc_files(&root, n)?); }
    // check before copying: a broken file is reported now, not at every start
    let mut files = vec![];
    for r in &rels {
        let d = read_ci(&root, r).ok_or_else(|| format!("{} is missing from {}", r, root.display()))?;
        files.push((r.clone(), d));
    }
    let tmp = cache_dir().with_extension("part");
    let _ = std::fs::remove_dir_all(&tmp);
    for (r, d) in &files {
        let p = tmp.join(r);
        std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| format!("cannot write {}: {}", tmp.display(), e))?;
        std::fs::write(&p, d).map_err(|e| format!("cannot write {}: {}", p.display(), e))?;
    }
    let data = read_from(&tmp)?;
    let dst = cache_dir();
    let _ = std::fs::remove_dir_all(&dst);
    std::fs::rename(&tmp, &dst).map_err(|e| format!("cannot put the game files in {}: {}", dst.display(), e))?;
    let _ = DATA.set(data);
    Ok(())
}

fn read_from(dir: &Path) -> Result<GameData, String> {
    let rd = |r: &str| std::fs::read(dir.join(r)).map_err(|_| format!("game file {} not found", r));
    let lmt = [rd(LMTS[0])?, rd(LMTS[1])?, rd(LMTS[2])?];
    for (i, l) in lmt.iter().enumerate() { crate::lmt::Lmt::read(l.clone()).map_err(|e| format!("{}: {}", LMTS[i], e))?; }
    let face = rd(FACE)?;
    crate::lmt::Lmt::read(face.clone()).map_err(|e| format!("{}: {}", FACE, e))?;
    let hunter = crate::skel::read_mod3(&rd(BODY)?).map_err(|e| format!("{}: {}", BODY, e))?;
    let mut npc: [Vec<(String, Vec<u8>)>; 2] = [vec![], vec![]];
    for (i, n) in NPCS.iter().enumerate() {
        let mut files = vec![];
        collect(&dir.join("npc").join(n), dir, &mut files);
        for t in npc_textures(&files) { if let Ok(d) = std::fs::read(dir.join(&t)) { files.push((t, d)); } }
        if !files.iter().any(|f| f.0.ends_with(".mod3")) { return Err(format!("preview model {} not found", n)); }
        npc[i] = files;
    }
    Ok(GameData { lmt, face, hunter, npc, wwev: rd(WWEV)?, wwbk: rd(WWBK)? })
}

/// the chunk root: the picked folder, a parent of it (a subfolder was picked) or a `chunk` folder inside it
fn find_root(p: &Path) -> Option<PathBuf> {
    let ok = |r: &Path| r.join(LMTS[0]).is_file() && r.join(FACE).is_file();
    p.ancestors().take(6).find(|r| ok(r)).map(|r| r.to_path_buf())
        .or_else(|| std::fs::read_dir(p).ok()?.flatten().map(|e| e.path()).find(|r| r.is_dir() && ok(r)))
}

/// a file by its path inside the chunk, any letter case
fn read_ci(root: &Path, rel: &str) -> Option<Vec<u8>> {
    if let Ok(d) = std::fs::read(root.join(rel)) { return Some(d); }
    let p = root.join(rel);
    let want = p.file_name()?.to_string_lossy().to_lowercase();
    let e = std::fs::read_dir(p.parent()?).ok()?.flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == want)?;
    std::fs::read(e.path()).ok()
}

/// body, face and hair models of an NPC (mod3 + mrl3) and their colour textures, as paths inside the chunk
fn npc_files(root: &Path, npc: &str) -> Result<Vec<String>, String> {
    let mut out = vec![];
    let mut mats = vec![];
    for part in ["", "_face", "_hair"] {
        for ext in ["mod3", "mrl3"] {
            let rel = format!("npc/{0}/mod/{0}{1}.{2}", npc, part, ext);
            let d = read_ci(root, &rel).ok_or_else(|| format!("{} is missing from {}", rel, root.display()))?;
            if ext == "mrl3" { mats.push((rel.clone(), d)); }
            out.push(rel);
        }
    }
    for t in npc_textures(&mats) { if read_ci(root, &t).is_some() && !out.contains(&t) { out.push(t); } }
    Ok(out)
}
fn npc_textures(files: &[(String, Vec<u8>)]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for (n, d) in files {
        if !n.ends_with(".mrl3") { continue; }
        for t in crate::model::mrl_albedo(d).values() {
            let t = format!("{}.tex", t.to_lowercase().replace('\\', "/"));
            if !out.contains(&t) && !files.iter().any(|f| f.0 == t) { out.push(t); }
        }
    }
    out
}
/// files under `dir`, named by their path from `base` with forward slashes
fn collect(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() { collect(&p, base, out); continue; }
        let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/").to_lowercase();
        if let Ok(d) = std::fs::read(&p) { out.push((rel, d)); }
    }
}
