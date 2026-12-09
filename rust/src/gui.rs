//! The window: 1 dance file, 2 gesture to replace, 3 make the zip on the left; the hunter preview (stick figure) on the right.
use crate::convert::{self, Conv};
use crate::retarget::{Hunter, Mmd};
use crate::{lmt, pmx, skel, vmd, zipw};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontFamily, FontId, Pos2, Rect, Rounding, Sense, Stroke};
use crate::math::norm;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const SKY: Color32 = Color32::from_rgb(0x2F, 0xB0, 0xF0);
const SKY_DEEP: Color32 = Color32::from_rgb(0x0B, 0x6E, 0xA8);
const INK: Color32 = Color32::from_rgb(0x1E, 0x2A, 0x36);
const SUB: Color32 = Color32::from_rgb(0x5B, 0x6B, 0x7A);
const PANEL: Color32 = Color32::from_rgb(0xF4, 0xF8, 0xFB);
const GREEN: Color32 = Color32::from_rgb(0x22, 0xB5, 0x73);
const RED: Color32 = Color32::from_rgb(0xD6, 0x45, 0x45);
const LEFT: Color32 = Color32::from_rgb(0x2F, 0x8F, 0xE0);
const RIGHT: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x2F);

/// the hunter motion files we can change (index = file number used in saved names)
pub struct MFile { pub path: &'static str, pub tail: &'static str, id: usize }
impl MFile {
    /// the game's own file (built in, see gamedata)
    pub fn vanilla(&self) -> &'static [u8] { crate::gamedata::get().lmt[self.id] }
}
pub static FILES: [MFile; 3] = [
    MFile { path: "nativePC/hm/common/mot/co00_06/co00_06.lmt", tail: "co00_06/co00_06.lmt", id: 0 },
    MFile { path: "nativePC/hm/common/mot/co00_07/co00_07.lmt", tail: "co00_07/co00_07.lmt", id: 1 },
    MFile { path: "nativePC/hm/common/mot/co00_03/co00_03.lmt", tail: "co00_03/co00_03.lmt", id: 2 },
];
/// what the app lists: a range of whole-body entries of one file
/// finder: whether the number-finder pack fills this list (not for everyday actions like walking)
#[cfg_attr(not(feature = "dev"), allow(dead_code))] // read by the developer commands
pub struct Kind { pub word: &'static str, pub title: &'static str, pub file: usize, pub lo: usize, pub hi: usize, pub still: bool, pub finder: bool }
pub static KINDS: [Kind; 2] = [
    Kind { word: "Gesture", title: "Gestures", file: 2, lo: 300, hi: 496, still: false, finder: true },
    Kind { word: "Pose", title: "Poses", file: 0, lo: 260, hi: 283, still: false, finder: true },
];
/// whole-body entries of a motion file in a range (the others only move a few bones on top of something else)
pub fn slot_list(l: &lmt::Lmt, lo: usize, hi: usize) -> Vec<usize> {
    (lo..=hi.min(l.offsets.len().saturating_sub(1))).filter(|&i| l.entry(i).ok().flatten().map(|e| e.tracks.iter().filter(|t| t.usage == 0).count() >= 60).unwrap_or(false)).collect()
}
/// names we know: (file, entry, name). co00_03 350-480 from 时一's table (caimogu), 481-496 from the "MHW Gestures 2" extraction list
const SLOT_NAMES: &[(usize, usize, &str)] = &[
    // co00_06 260-283 = photo-mode poses; set names from the game text (cm_chat 'Cutesy Pose' ...), ranges from Kong in game
    (0, 260, "Cutesy Pose 1"), (0, 261, "Cutesy Pose 2"), (0, 262, "Cutesy Pose 3"), (0, 263, "Cutesy Pose 4"), (0, 264, "Cutesy Pose (Reversed) 1"), (0, 265, "Cutesy Pose (Reversed) 2"), (0, 266, "Powerful Pose 1"), (0, 267, "Powerful Pose 2"), (0, 268, "Powerful Pose 3"), (0, 269, "Powerful Pose 4"), (0, 270, "Powerful Pose 5"), (0, 271, "Powerful Pose 6"), (0, 272, "Crouching Pose 1"), (0, 273, "Crouching Pose 2"), (0, 274, "Crouching Pose 3"), (0, 275, "Crouching Pose 4"), (0, 276, "Crouching Pose 5"), (0, 277, "Unique Pose 1"), (0, 278, "Unique Pose 2"), (0, 279, "Unique Pose 3"), (0, 280, "Unique Pose 4"), (0, 281, "Unique Pose 5"), (0, 282, "Unique Pose 6"), (0, 283, "Unique Pose 7"),
    (2, 350, "Sit (seiza) - start"), (2, 351, "Sit (seiza) - loop"), (2, 352, "Sit (seiza) - stand up"),
    (2, 353, "Ninja Star - wind-up"), (2, 354, "Ninja Star - throw"), (2, 355, "Ninja Star - aim loop"), (2, 356, "Ninja Star - end"),
    (2, 357, "Sumo Slap - ready"), (2, 358, "Sumo Slap - slaps loop"), (2, 359, "Sumo Slap - end"),
    (2, 360, "Play Possum - fall"), (2, 361, "Play Possum - loop"), (2, 362, "Play Possum - get up"),
    (2, 363, "Kowtow - start"), (2, 364, "Kowtow - loop"), (2, 365, "Kowtow - get up"),
    (2, 366, "Sleep - lie down"), (2, 367, "Sleep - loop"), (2, 368, "Sleep - get up"),
    (2, 369, "Kneel - start"), (2, 370, "Kneel - loop"), (2, 371, "Kneel - get up"),
    (2, 372, "Victory pose (passionate)"), (2, 373, "Victory pose (mysterious)"), (2, 374, "Victory pose (lively)"),
    (2, 377, "Light dance - step in"), (2, 378, "Light dance - start"), (2, 379, "Light dance - loop"), (2, 380, "Light dance - end"),
    (2, 383, "Alluring dance - step in"), (2, 384, "Alluring dance - start"), (2, 385, "Alluring dance - loop"), (2, 386, "Alluring dance - end"),
    (2, 389, "Wild dance - step in"), (2, 390, "Wild dance - start"), (2, 391, "Wild dance - loop"), (2, 392, "Wild dance - end"),
    (2, 393, "Lively dance - start?"), (2, 394, "Lively dance - middle?"), (2, 395, "Lively dance - end?"),
    (2, 396, "Exciting dance - start"), (2, 397, "Exciting dance - loop"), (2, 398, "Charming dance - start"), (2, 399, "Charming dance - loop"),
    (2, 402, "Clap - start"), (2, 403, "Clap - loop"), (2, 404, "Regret (stomp) - start"), (2, 405, "Regret (stomp) - loop"),
    (2, 406, "Hula dance - start"), (2, 407, "Hula dance - loop"), (2, 408, "Box step - start"), (2, 409, "Box step - loop"),
    (2, 411, "SFV Hadoken"), (2, 412, "Shoryuken"), (2, 413, "Fighting stance loop"),
    (2, 414, "DMC Dual Guns - start"), (2, 415, "DMC Dual Guns - shoot"), (2, 416, "DMC Dual Guns - pose"), (2, 417, "DMC Dual Guns - end"),
    (2, 419, "FFXIV Jump - in the air"), (2, 420, "FFXIV Jump - landing"),
    (2, 423, "Air chair (Squat Day?) - start"), (2, 424, "Air chair - loop"), (2, 425, "Air chair - end"),
    (2, 426, "Cheer - start"), (2, 427, "Cheer - loop"), (2, 428, "Cheer - end"), (2, 429, "Cheer - end 2"),
    (2, 430, "Hip Hop Dance - start"), (2, 431, "Hip Hop Dance - loop"), (2, 432, "Cool Dance - start"), (2, 433, "Cool Dance - loop"),
    (2, 434, "Pop Star Dance - start"), (2, 435, "Pop Star Dance - loop"), (2, 436, "Step Dance - start"), (2, 437, "Step Dance - loop"), (2, 438, "Step Dance - end"),
    (2, 439, "Witcher 3 Igni - loop"), (2, 440, "Witcher 3 Igni - end"), (2, 441, "Witcher 3 big Igni"), (2, 442, "Witcher 3 big Igni - end"),
    (2, 444, "Happy Hunting! - start"), (2, 445, "Happy Hunting! - end"),
    (2, 454, "Witcher 3 Igni (2) - loop"), (2, 455, "Witcher 3 Igni (2) - end"), (2, 457, "Witcher 3 big Igni (2) - loop"), (2, 458, "Witcher 3 big Igni (2) - end"),
    (2, 459, "Salute - start"), (2, 460, "Salute - loop"), (2, 461, "Salute - end"),
    (2, 462, "Genuflect - start"), (2, 463, "Genuflect - loop"), (2, 464, "Genuflect - end"),
    (2, 465, "Flourish (sword dance) - start"), (2, 466, "Flourish - loop"), (2, 467, "Flourish - end"),
    (2, 468, "Raccoon City zombie - turn"), (2, 469, "Raccoon City zombie - turn back"), (2, 470, "Raccoon City - zombie bite"), (2, 471, "Raccoon City - bite (normal)"),
    (2, 472, "Raccoon City - zombie eating"), (2, 473, "Raccoon City - zombie walk"), (2, 474, "Raccoon City - zombie walk loop"), (2, 475, "Raccoon City - zombie stand"),
    (2, 476, "Raccoon City - zombie run"), (2, 477, "Raccoon City - zombie run loop"), (2, 478, "Raccoon City - zombie stand 2"), (2, 479, "Raccoon City - zombie stand loop"), (2, 480, "Raccoon City - zombie lunge"),
    (2, 481, "Swag Dance Step - start"), (2, 482, "Swag Dance Step - loop"), (2, 483, "Swag Power Move - start"), (2, 484, "Swag Power Move - spin loop"),
    (2, 485, "Swag Dance Step - end"), (2, 486, "Back to wave"), (2, 487, "Clean Dance Step - start"), (2, 488, "Clean Dance Step - loop"),
    (2, 489, "Clean Power Move - start"), (2, 490, "Clean Power Move - main"), (2, 491, "Clean Power Move - end"), (2, 492, "Point to wave"),
    (2, 493, "Hype Up Dance Step"), (2, 494, "Hype Up Clap"), (2, 495, "Swag Dance Entry"), (2, 496, "Clean Dance Entry"),
];
static GIGI: &[u8] = include_bytes!("data/gigi_skeleton.pmx");
/// dances we know by their length in game frames
const KNOWN: &[(u32, &str)] = &[(9462, "Mesmerizer"), (8080, "CH4NGE"), (14234, "Happy Halloween"), (14802, "HIASOBI"), (8194, "Looping the Rooms"), (9686, "Rabbit Hole")];

fn f(sz: f32) -> FontId { FontId::new(sz, FontFamily::Proportional) }
fn fb(sz: f32) -> FontId { FontId::new(sz, FontFamily::Name("bold".into())) }

const OTOMO_PATH: &str = "nativePC/otomo/common/mot/otomo_05/otomo_05.lmt";
const OTOMO_TAIL: &str = "otomo_05/otomo_05.lmt";

#[derive(Default)]
struct Saved { names: BTreeMap<usize, String>, names_v: u32, made: Vec<(u32, String)>, base: Option<String>, loop_on: bool, centre: Option<bool>, model: Option<String>, view: u8, face_map: [u32; 10], palico: bool }
impl Saved {
    fn from_json(s: &str) -> Saved {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(s) else { return Saved::default() };
        let mut o = Saved::default();
        if let Some(m) = v["names"].as_object() { for (k, x) in m { if let (Ok(k), Some(x)) = (k.parse(), x.as_str()) { o.names.insert(k, x.to_string()); } } }
        o.names_v = v["names_v"].as_u64().unwrap_or(1) as u32;
        if let Some(a) = v["made"].as_array() { for x in a { if let (Some(f), Some(n)) = (x[0].as_u64(), x[1].as_str()) { o.made.push((f as u32, n.to_string())); } } }
        o.base = v["base"].as_str().map(String::from);
        o.loop_on = v["loop"].as_bool().unwrap_or(false);
        o.centre = v["centre"].as_bool();
        o.palico = v["palico"].as_bool().unwrap_or(false);
        o.model = v["model"].as_str().map(String::from);
        o.face_map = crate::faces::default_map();
        if let Some(a) = v["face_map"].as_array() { for (i, x) in a.iter().enumerate().take(10) { if let Some(x) = x.as_u64() { o.face_map[i] = x as u32; } } }
        o.view = v["view"].as_u64().map(|x| x.min(3) as u8).unwrap_or(1);
        if v["views_v"].as_u64().unwrap_or(1) < 2 && o.view == 2 { o.view = 3; }
        o
    }
    fn to_json(&self) -> String {
        let names: serde_json::Map<String, serde_json::Value> = self.names.iter().map(|(k, v)| (k.to_string(), serde_json::Value::from(v.clone()))).collect();
        serde_json::to_string_pretty(&serde_json::json!({"names": names, "names_v": 2, "made": self.made.iter().map(|(f, n)| serde_json::json!([f, n])).collect::<Vec<_>>(),
            "base": self.base, "loop": self.loop_on, "centre": self.centre, "model": self.model, "view": self.view, "views_v": 2, "face_map": self.face_map.to_vec(), "palico": self.palico})).unwrap()
    }
}

pub struct App {
    root: PathBuf,
    vmd: Option<(PathBuf, vmd::Vmd)>,
    face: Option<(PathBuf, vmd::Vmd)>,
    model: Option<PathBuf>,
    mmd: Mmd,
    hunter: Hunter,
    base: Option<PathBuf>,
    base_lmt: Vec<lmt::Lmt>, // per file
    van: Vec<lmt::Lmt>,
    lists: Vec<Vec<usize>>,
    kind: usize,
    slot: usize,
    still: bool,
    conv: Option<Conv>,
    dirty: bool,
    playing: bool,
    t: f64,
    yaw: f32,
    pitch: f32,
    mod_name: String,
    loop_on: bool,
    centre: bool,
    saved: Saved,
    status: (String, bool),
    last_zip: Option<PathBuf>,
    shot: Option<(PathBuf, u32, bool)>,
    shot_zip: bool,
    renaming: Option<(usize, String)>,
    scroll_to_slot: u32,
    show_orig: bool,
    orig: Option<(usize, usize, Conv)>,
    ot: f64,
    body: Option<crate::model::Model>,
    npc: Option<(u8, crate::model::Model)>,
    facelib: crate::faces::FaceLib,
    face_edited: bool,
    face_hover: Option<u32>,
    closeup: bool,
    /// sounds to play in the gesture: (audio, start game frame)
    sounds: Vec<(crate::sound::Clip, u32)>,
    /// sounds playing in the app: (output, dance frame it started at, wall clock start, last frame shown, sounds signature)
    audio: Option<(crate::sound::Out, f64, std::time::Instant, f64, u64)>,
    /// sound bar being dragged: (index, grab point in frames from its start)
    snd_drag: Option<(usize, f64)>,
    /// character mod zips found for the Characters menu (filled when the menu first opens)
    chars: Option<Vec<(String, PathBuf)>>,
    /// no sound output device: stop trying
    audio_off: bool,
    zoom: f32,
    pan: egui::Vec2,
    rules_open: bool,
}

impl App {
    pub fn new(ctx: &egui::Context, root: PathBuf, shot: Option<PathBuf>, shot_zip: bool, files: Vec<PathBuf>, slot: Option<usize>) -> App {
        look(ctx);
        let mut saved = std::fs::read_to_string(root.join("work").join("settings.json")).map(|s| Saved::from_json(&s)).unwrap_or_else(|_| Saved { view: 1, ..Default::default() });
        if saved.face_map == [0; 10] { saved.face_map = crate::faces::default_map(); }
        let mmd = Mmd::new(pmx::read(GIGI).expect("built-in skeleton"));
        let hunter = Hunter::new(skel::builtin(), &mmd).expect("built-in hunter");
        let van: Vec<lmt::Lmt> = FILES.iter().map(|k| lmt::Lmt::read(k.vanilla().to_vec()).expect("game motion file")).collect();
        // Gestures: only the rows we have a name for (unnamed ones are left out); poses (co00_06 260-283) are all listed (#1-#24)
        let lists: Vec<Vec<usize>> = KINDS.iter().map(|k| slot_list(&van[k.file], k.lo, k.hi).into_iter()
            .filter(|&s| k.file != 2 || SLOT_NAMES.iter().any(|x| x.0 == k.file && x.1 == s)).collect()).collect();
        let mut app = App {
            root, vmd: None, face: None, model: None, mmd, hunter, base: None, base_lmt: van.iter().map(|l| lmt::Lmt::read(l.data.clone()).unwrap()).collect(), van, lists,
            kind: 1, still: false, slot: 260, conv: None, dirty: false, playing: true, t: 0.0, yaw: 0.35, pitch: 0.12, mod_name: String::new(),
            loop_on: saved.loop_on, centre: saved.centre.unwrap_or(true), saved, status: (String::new(), false), last_zip: None,
            shot: shot.map(|p| (p, 0, false)), shot_zip, renaming: None, scroll_to_slot: 6, show_orig: false, orig: None, ot: 0.0, body: None, npc: None, facelib: crate::faces::FaceLib::new(), face_edited: false, face_hover: None, closeup: false, sounds: vec![], audio: None, audio_off: false, chars: None, snd_drag: None, zoom: 1.0, pan: egui::Vec2::ZERO, rules_open: false,
        };
        if let Some(b) = app.saved.base.clone() { let p = PathBuf::from(b); if p.exists() { app.set_base(Some(p)); } }
        if let Some(m) = app.saved.model.clone() { let p = PathBuf::from(m); if p.exists() { app.body = crate::model::Model::load(&p, &app.hunter).ok(); } }
        // names typed before slots were keyed by kind: they were all gestures
        if app.saved.names_v < 2 { app.saved.names_v = 2; }
        app.slot = (260..=283).find(|&s| !app.changed(s)).unwrap_or(260);
        if let Some(s) = slot { app.kind = (s / 1000).min(KINDS.len() - 1); app.slot = s % 1000; app.still = KINDS[app.kind].still; }
        app.loop_on = app.default_loop();
        app.open_files(files);
        app
    }

    fn save(&mut self) {
        self.saved.loop_on = self.loop_on; self.saved.centre = Some(self.centre);
        self.saved.base = self.base.as_ref().map(|p| p.to_string_lossy().to_string());
        let d = self.root.join("work");
        if let Err(e) = std::fs::create_dir_all(&d).and_then(|_| std::fs::write(d.join("settings.json"), self.saved.to_json())) {
            self.status = (format!("Settings not saved ({}): {}", d.display(), e), true);
        }
    }

    fn open_files(&mut self, paths: Vec<PathBuf>) {
        for p in paths {
            let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            // a file we cannot read must show an error, never close the window: catch any panic left in a reader
            let res: Result<String, String> = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if p.is_dir() { return self.set_model(&p); }
                let d = std::fs::read(&p).map_err(|e| e.to_string())?;
                match ext.as_str() {
                    "vpd" => {
                        let v = vmd::read_vpd(&d)?;
                        let stem = p.file_stem().unwrap().to_string_lossy().to_string();
                        self.mod_name = format!("Pose - {}", stem);
                        self.vmd = Some((p.clone(), v)); self.face = None; self.dirty = true; self.t = 0.0; self.still = true; self.show_orig = false; self.face_edited = false;
                        let note = self.drop_sounds();
                        Ok(format!("Loaded the pose {}.{}", p.file_name().unwrap().to_string_lossy(), note))
                    }
                    "vmd" => {
                        let v = vmd::read(&d)?;
                        let body = has_body(&v);
                        if !body && !v.morphs.is_empty() {
                            self.face = Some((p.clone(), v)); self.dirty = true; self.face_edited = false;
                            Ok("Face file added: its face keys are used for the expressions.".into())
                        } else if !body {
                            Err("this .vmd has no body motion (maybe a camera file)".into())
                        } else {
                            let stem = p.file_stem().unwrap().to_string_lossy().to_string();
                            self.mod_name = format!("Dance - {}", stem);
                            self.vmd = Some((p.clone(), v)); self.face = None; self.dirty = true; self.t = 0.0; self.playing = true; self.show_orig = false; self.face_edited = false;
                            let note = self.drop_sounds();
                            Ok(format!("Loaded {}.{}", p.file_name().unwrap().to_string_lossy(), note))
                        }
                    }
                    "pmx" => {
                        let m = Mmd::new(pmx::read(&d)?);
                        let h = Hunter::new(skel::builtin(), &m)?;
                        self.mmd = m; self.hunter = h; self.model = Some(p.clone()); self.dirty = true;
                        Ok(format!("Using the skeleton of {}.", p.file_name().unwrap().to_string_lossy()))
                    }
                    "zip" if is_dance_zip(&p) => self.open_dance_zip(&p, &d),
                    "zip" if read_base(&p, &self.van).is_err() => self.set_model(&p),
                    "mod3" => self.set_model(&p),
                    "zip" | "lmt" => { self.set_base(Some(p.clone())); Ok("Gesture file to add to changed.".into()) }
                    _ => Err("drop a .vmd dance or .vpd pose, or the zip they came in (or a .pmx model, or a dance-pack .zip)".into()),
                }
            })).unwrap_or_else(|_| Err("this file looks damaged and could not be read".into()));
            match res { Ok(s) => self.status = (s, false), Err(e) => self.status = (format!("{}: {}", p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(), e), true) }
        }
        self.reconvert();
    }

    /// a downloaded MMD dance zip: the dance with the most body keys, its face-only .vmd if there is one, else a .vpd pose
    fn open_dance_zip(&mut self, p: &Path, d: &[u8]) -> Result<String, String> {
        let mut bodies: Vec<(String, vmd::Vmd, usize)> = vec![];
        let mut faces: Vec<(String, vmd::Vmd, usize)> = vec![];
        let mut poses: Vec<(String, vmd::Vmd)> = vec![];
        for (n, data) in crate::zipw::read_zip(d)? {
            let l = n.to_lowercase();
            let short = n.rsplit('/').next().unwrap_or(&n).to_string();
            if l.ends_with(".vmd") {
                let Ok(v) = vmd::read(&data) else { continue };
                if has_body(&v) { let k = v.bones.values().map(|x| x.len()).sum(); bodies.push((short, v, k)); }
                else if !v.morphs.is_empty() { let k = v.morphs.values().map(|x| x.len()).sum(); faces.push((short, v, k)); }
            } else if l.ends_with(".vpd") {
                if let Ok(v) = vmd::read_vpd(&data) { poses.push((short, v)); }
            }
        }
        let zip_name = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
        bodies.sort_by_key(|b| std::cmp::Reverse(b.2));
        faces.sort_by_key(|f| std::cmp::Reverse(f.2));
        if !bodies.is_empty() {
            let (name, v, _) = bodies.remove(0);
            let vp = p.join(&name);
            self.mod_name = format!("Dance - {}", vp.file_stem().unwrap_or_default().to_string_lossy());
            self.vmd = Some((vp, v)); self.face = None; self.dirty = true; self.t = 0.0; self.playing = true; self.show_orig = false; self.face_edited = false;
            let mut msg = format!("Loaded {} from {}.", name, zip_name);
            if let Some((fname, fv, _)) = faces.into_iter().next() { msg += &format!(" Face keys from {}.", fname); self.face = Some((p.join(fname), fv)); }
            if !bodies.is_empty() { msg += &format!(" The zip has {} other dance{} ({}); unzip it and drop the one you want.", bodies.len(), if bodies.len() > 1 { "s" } else { "" }, bodies.iter().map(|b| b.0.as_str()).collect::<Vec<_>>().join(", ")); }
            msg += &self.drop_sounds();
            return Ok(msg);
        }
        if let Some((name, v)) = poses.into_iter().next() {
            let vp = p.join(&name);
            self.mod_name = format!("Pose - {}", vp.file_stem().unwrap_or_default().to_string_lossy());
            self.vmd = Some((vp, v)); self.face = None; self.dirty = true; self.t = 0.0; self.still = true; self.show_orig = false; self.face_edited = false;
            let note = self.drop_sounds();
            return Ok(format!("Loaded the pose {} from {}.{}", name, zip_name, note));
        }
        if !faces.is_empty() { return Err("this zip only has face keys; drop the dance first".into()); }
        Err("no MMD dance (.vmd) or pose (.vpd) with body motion in this zip".into())
    }

    /// a character mod (zip or .mod3) shown instead of the stick figure
    pub fn set_model(&mut self, p: &Path) -> Result<String, String> {
        let m = crate::model::Model::load(p, &self.hunter)?;
        let msg = format!("Showing {} on the preview ({} triangles).", m.name, m.tris);
        self.body = Some(m); self.saved.model = Some(p.to_string_lossy().to_string()); self.saved.view = 3; self.save();
        Ok(msg)
    }

    /// sounds belong to the dance they were placed on: a new dance starts without them
    fn drop_sounds(&mut self) -> String {
        if self.sounds.is_empty() { return String::new(); }
        let n = self.sounds.len();
        self.sounds.clear(); self.audio = None; self.snd_drag = None;
        format!(" The {} sound{} of the last dance {} removed.", n, if n == 1 { "" } else { "s" }, if n == 1 { "was" } else { "were" })
    }

    fn set_base(&mut self, p: Option<PathBuf>) {
        match p {
            None => { self.base = None; self.base_lmt = self.van.iter().map(|l| lmt::Lmt::read(l.data.clone()).unwrap()).collect(); }
            Some(p) => match read_base(&p, &self.van) {
                Ok(l) => { self.base = Some(p); self.base_lmt = l; }
                Err(e) => { self.status = (format!("Cannot use {}: {}", p.display(), e), true); return; }
            },
        }
        self.save();
    }

    fn reconvert(&mut self) {
        if !self.dirty { return; }
        self.dirty = false;
        if let Some((_, v)) = &self.vmd {
            let mut c = convert::convert(v, &self.mmd, &self.hunter, 0, v.last_frame, self.centre, self.face.as_ref().map(|x| &x.1), &self.saved.face_map);
            if self.face_edited { if let Some(old) = &self.conv { if old.frames == c.frames { c.set_faces(old.faces.clone()); } else { self.face_edited = false; } } }
            self.t = self.t.min(c.frames as f64);
            self.conv = Some(c);
        }
    }

    fn entry_info(l: &lmt::Lmt, s: usize) -> Option<(u32, i32)> {
        let o = *l.offsets.get(s)? as usize;
        if o == 0 || o + 0x60 > l.data.len() { return None; }
        Some((u32::from_le_bytes(l.data[o + 12..o + 16].try_into().unwrap()), i32::from_le_bytes(l.data[o + 16..o + 20].try_into().unwrap())))
    }
    fn file(&self) -> usize { KINDS[self.kind].file }
    fn changed(&self, s: usize) -> bool { Self::entry_info(&self.base_lmt[self.file()], s) != Self::entry_info(&self.van[self.file()], s) }
    fn default_loop(&self) -> bool { Self::entry_info(&self.van[self.file()], self.slot).map(|x| x.1 >= 0).unwrap_or(false) }
    fn name_key(&self, s: usize) -> usize { self.file() * 1000 + s }
    fn slot_name(&self, s: usize) -> String {
        self.saved.names.get(&self.name_key(s)).cloned().or_else(|| SLOT_NAMES.iter().find(|x| x.0 == self.file() && x.1 == s).map(|x| x.2.to_string())).unwrap_or_default()
    }
    fn slot_now(&self, s: usize) -> (String, Color32) {
        let (fr, lp) = Self::entry_info(&self.base_lmt[self.file()], s).unwrap_or((0, 0));
        if !self.changed(s) { return (format!("original ({}{})", secs(fr), if lp >= 0 { ", loops" } else { "" }), SUB); }
        let name = self.saved.made.iter().rev().find(|x| x.0 == fr).map(|x| x.1.clone()).or_else(|| KNOWN.iter().find(|x| x.0 == fr).map(|x| x.1.to_string()));
        match name { Some(n) => (format!("now: {} ({})", n, secs(fr)), SKY_DEEP), None => (format!("changed by a mod ({})", secs(fr)), SKY_DEEP) }
    }

    /// the palico's gesture moves to add to: the dance pack's own, else the game's
    fn otomo_lmt(&self) -> Result<lmt::Lmt, String> {
        if let Some(b) = &self.base { if b.extension().map(|x| x.eq_ignore_ascii_case("zip")).unwrap_or(false) {
            if let Ok(z) = std::fs::read(b) {
                if let Some((_, d)) = zipw::read_zip(&z)?.into_iter().find(|x| x.0.replace('\\', "/").to_lowercase().ends_with(OTOMO_TAIL)) { return lmt::Lmt::read(d); }
            }
        } }
        lmt::Lmt::read(crate::gamedata::get().otomo.to_vec())
    }

    fn make_zip(&mut self) {
        let Some(c0) = &self.conv else { self.status = ("Open a dance (.vmd) or pose (.vpd) first.".into(), true); return; };
        let held;
        let c = if self.still { held = convert::still(&self.hunter, &c0.poses[((self.t / 2.0).floor() as usize).min(c0.poses.len() - 1)], 60); &held } else { c0 };
        let name = clean_name(&self.mod_name);
        let (k, base) = (&FILES[self.file()], &self.base_lmt[self.file()]);
        let res = (|| -> Result<(PathBuf, String), String> {
            let req0 = crate::sound::req_base(self.file(), self.slot);
            let snd_at: Vec<(u16, u32, u32)> = self.sounds.iter().enumerate().map(|(k, s)| (req0 + k as u16, s.1, s.1 + (s.0.secs() * 60.0).ceil() as u32 + 2)).collect();
            let data = lmt::add_entry(base, self.slot, self.slot, c.frames, if self.loop_on || self.still { 0 } else { -1 }, 2, &c.tracks, &snd_at)?;
            // read back: our entry decodes, every other entry unchanged
            let back = lmt::Lmt::read(data.clone())?;
            for i in 0..base.offsets.len() { if i != self.slot && back.offsets[i] != base.offsets[i] { return Err("check failed: another entry moved".into()); } }
            let e = back.entry(self.slot)?.ok_or("check failed: new gesture missing")?;
            if e.frames != c.frames + 1 || e.tracks.len() != c.tracks.len() { return Err("check failed: new gesture differs".into()); }
            let out = self.root.join("out"); std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            let zp = out.join(format!("{}.zip", name));
            // keep the other files of a dance-pack zip we add to
            let mut files: Vec<(String, Vec<u8>)> = vec![];
            let mut old: std::collections::BTreeMap<String, Vec<u8>> = Default::default();
            if let Some(b) = &self.base { if b.extension().map(|x| x.eq_ignore_ascii_case("zip")).unwrap_or(false) {
                if let Ok(z) = std::fs::read(b) { for (n, d) in zipw::read_zip(&z)? { if !n.to_lowercase().ends_with(k.tail) { old.insert(n.replace('\\', "/").to_lowercase(), d.clone()); files.push((n, d)); } } }
            } }
            files.push((k.path.to_string(), data));
            let mut pal_note = String::new();
            if let (true, Some(pe)) = (self.saved.palico, convert::palico_slot(self.file(), self.slot)) {
                // the palico's own header and timeline (its sounds/effects) on our moves; its hold loop follows as in the game
                let ot = self.otomo_lmt()?;
                let pd = lmt::add_entry(&ot, pe, pe, c.frames, -1, 2, &convert::palico_tracks(&c.tracks), &[])?;
                let pb = lmt::Lmt::read(pd.clone())?;
                for i in 0..ot.offsets.len() { if i != pe && pb.offsets[i] != ot.offsets[i] { return Err("check failed: another palico entry moved".into()); } }
                pb.entry(pe)?.ok_or("check failed: palico dance missing")?;
                files.retain(|x| !x.0.replace('\\', "/").to_lowercase().ends_with(OTOMO_TAIL));
                files.push((OTOMO_PATH.to_string(), pd));
                pal_note = " The palico dances too.".into();
            }
            // sounds: our bank + the player sound event list and bank list (the pack's other gestures' sounds are kept)
            let new: Vec<(u16, Vec<u8>)> = self.sounds.iter().enumerate().map(|(k, s)| (req0 + k as u16, crate::sound::adpcm_wem(&s.0))).collect();
            if let Some(sf) = crate::sound::pack_files(&old, req0, &new)? {
                let is_snd = |n: &str| { let n = n.replace('\\', "/").to_lowercase(); sf.iter().any(|x| x.0.to_lowercase() == n) };
                files.retain(|x| !is_snd(&x.0));
                files.extend(sf);
            }
            zipw::write_zip(&zp, &files)?;
            Ok((zp, pal_note))
        })();
        match res {
            Ok((zp, pal_note)) => {
                let dance = self.vmd.as_ref().map(|x| x.0.file_stem().unwrap().to_string_lossy().to_string()).unwrap_or_default();
                if !self.still { self.saved.made.push((c0.frames, dance)); }
                let n = self.lists[self.kind].iter().position(|&x| x == self.slot).map(|i| i + 1).unwrap_or(0);
                let nm = self.slot_name(self.slot);
                let what = if !nm.is_empty() { nm } else { format!("{} #{}", KINDS[self.kind].word.to_lowercase(), n) };
                self.status = (format!("Made \"{}\" ({}). Install it with your mod manager (only one mod that changes this motion file can be on{}).", zp.file_name().unwrap().to_string_lossy(), what, if self.sounds.is_empty() { "" } else { ", and one that changes the player sound list" }) + &pal_note, false);
                self.last_zip = Some(zp);
                self.save();
            }
            Err(e) => self.status = (format!("Could not make the zip: {}", e), true),
        }
    }

    fn step_title(ui: &mut egui::Ui, n: &str, t: &str) {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 13.0, SKY);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, n, fb(15.0), Color32::WHITE);
            ui.label(egui::RichText::new(t).font(fb(18.0)).color(INK));
        });
    }

    fn left(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(egui::RichText::new("MMD dance or pose  ->  hunter").font(fb(22.0)).color(INK));
        ui.add_space(4.0);
        // 1 dance
        Self::step_title(ui, "1", "Dance or pose file");
        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new("Open .vmd / .vpd ...").font(f(15.0))).clicked() { let p = open_dialog("MMD motion or pose (.vmd, .vpd, or the .zip they came in)\0*.vmd;*.vpd;*.zip\0MMD model (.pmx)\0*.pmx\0\0", "Pick the dance (.vmd) and, if it has one, its face file, a pose (.vpd), or the zip they came in"); self.open_files(p); }
            ui.label(egui::RichText::new("or drop it on the window").font(f(14.0)).color(SUB));
        });
        match &self.vmd {
            Some((p, v)) => {
                ui.label(egui::RichText::new(p.file_name().unwrap().to_string_lossy()).font(fb(15.0)).color(INK));
                ui.label(egui::RichText::new(format!("{}  ·  made for {}", if v.last_frame == 0 { "still pose".to_string() } else { secs(v.last_frame * 2) }, if v.model.is_empty() { "?" } else { &v.model })).font(f(14.0)).color(SUB));
                let fl = match &self.face { Some((fp, _)) => format!("Faces from {}", fp.file_name().unwrap().to_string_lossy()), None if !v.morphs.is_empty() => "Faces from the dance's own face keys".into(), None => "No face keys (drop the face .vmd if it came with one)".into() };
                ui.label(egui::RichText::new(fl).font(f(14.0)).color(SUB));
            }
            None => { ui.label(egui::RichText::new("Nothing open yet.").font(f(15.0)).color(SUB)); }
        }
        ui.label(egui::RichText::new(format!("MMD skeleton: {}", self.model.as_ref().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).unwrap_or("built-in (Gigi Murin MMD model)".into()))).font(f(13.0)).color(SUB));
        ui.add_space(10.0);

        // 2 gesture
        Self::step_title(ui, "2", "What to replace");
        ui.horizontal_wrapped(|ui| {
            for (i, k) in KINDS.iter().enumerate() {
                if ui.selectable_label(self.kind == i, egui::RichText::new(k.title).font(fb(15.0))).clicked() && self.kind != i {
                    self.kind = i; self.still = k.still || self.vmd.as_ref().map(|v| v.1.last_frame == 0).unwrap_or(false);
                    self.slot = self.lists[i].iter().copied().find(|&s| !self.changed(s)).unwrap_or(self.lists[i][0]);
                    self.loop_on = self.default_loop(); self.scroll_to_slot = 6; self.ot = 0.0;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Add to:").font(f(14.0)).color(SUB));
            if ui.selectable_label(self.base.is_none(), egui::RichText::new("the game's originals").font(f(14.0))).clicked() { self.set_base(None); }
            if ui.selectable_label(self.base.is_some(), egui::RichText::new("my mod pack ...").font(f(14.0))).clicked() {
                if let Some(p) = open_dialog("Dance pack (.zip or .lmt)\0*.zip;*.lmt\0\0", "Pick the dance pack zip to add this dance to").into_iter().next() { self.set_base(Some(p)); }
            }
        });
        if let Some(b) = &self.base { ui.label(egui::RichText::new(format!("{} (its other dances stay)", b.file_name().unwrap().to_string_lossy())).font(f(13.0)).color(SKY_DEEP)); }
        egui::ScrollArea::vertical().max_height(ui.available_height() - 250.0).auto_shrink([false, false]).show(ui, |ui| {
            let list = self.lists[self.kind].clone();
            for (n, &s) in list.iter().enumerate() {
                let (now, col) = self.slot_now(s);
                let sel = s == self.slot;
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                let p = ui.painter();
                p.rect_filled(r.shrink2(vec2(0.0, 1.0)), Rounding::same(6.0), if sel { Color32::from_rgb(0xDD, 0xF1, 0xFC) } else if resp.hovered() { PANEL } else { Color32::WHITE });
                if sel { p.rect_stroke(r.shrink2(vec2(0.0, 1.0)), Rounding::same(6.0), Stroke::new(2.0f32, SKY)); }
                let nm = self.slot_name(s);
                p.text(pos2(r.left() + 10.0, r.top() + 11.0), Align2::LEFT_CENTER, if !nm.is_empty() { nm.clone() } else { format!("{} #{}{}", KINDS[self.kind].word, n + 1, if nm.is_empty() { String::new() } else { format!("  ·  {}", nm) }) }, fb(14.0), INK);
                p.text(pos2(r.right() - 10.0, r.top() + 11.0), Align2::RIGHT_CENTER, format!("entry {}", s), f(12.0), SUB);
                p.text(pos2(r.left() + 10.0, r.top() + 29.0), Align2::LEFT_CENTER, now, f(13.0), col);
                if sel && self.scroll_to_slot > 0 { resp.scroll_to_me(Some(egui::Align::Center)); self.scroll_to_slot -= 1; ui.ctx().request_repaint(); }
                if resp.clicked() { if self.slot != s { self.slot = s; self.loop_on = self.default_loop(); self.ot = 0.0; } self.show_orig = true; self.playing = true; }
                if resp.double_clicked() { self.renaming = Some((s, nm)); }
            }
        });
        let mut done = None;
        if let Some((s, txt)) = &mut self.renaming {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("Name for entry {}:", s)).font(f(14.0)));
                let r = ui.add(egui::TextEdit::singleline(txt).desired_width(150.0));
                r.request_focus();
                if ui.button("OK").clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) { done = Some((*s, txt.clone())); }
            });
        } else {
            ui.label(egui::RichText::new("Double-click a row to write down its name in game.").font(f(13.0)).color(SUB));
        }
        if let Some((s, t)) = done { let key = self.name_key(s); if t.trim().is_empty() { self.saved.names.remove(&key); } else { self.saved.names.insert(key, t.trim().to_string()); } self.renaming = None; self.save(); }
        ui.add_space(8.0);

        // 3 zip
        Self::step_title(ui, "3", "Make the mod zip");
        ui.horizontal(|ui| {
            let one = self.vmd.as_ref().map(|v| v.1.last_frame == 0).unwrap_or(false);
            ui.add_enabled_ui(!one, |ui| { ui.checkbox(&mut self.still, egui::RichText::new("Still pose (frame shown)").font(f(14.0))); });
            ui.add_enabled_ui(!self.still, |ui| { if ui.checkbox(&mut self.loop_on, egui::RichText::new("Loop").font(f(14.0))).changed() { self.save(); } });
            if ui.checkbox(&mut self.centre, egui::RichText::new("Start where the hunter stands").font(f(14.0))).changed() { self.dirty = true; self.save(); }
        });
        let pal_ok = convert::palico_slot(self.file(), self.slot).is_some();
        ui.add_enabled_ui(pal_ok, |ui| {
            let r = ui.checkbox(&mut self.saved.palico, egui::RichText::new("Palico dances too").font(f(14.0)));
            let r = if pal_ok { r.on_hover_text("Your palico does the same dance at its size when it answers this gesture (adds the palico's move file to the zip)") } else { r.on_disabled_hover_text("The palico has a move of its own to change only for the Poses list (not its last 3)") };
            if r.changed() { self.save(); }
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Zip name").font(f(14.0)).color(SUB));
            ui.add(egui::TextEdit::singleline(&mut self.mod_name).font(f(15.0)).desired_width(270.0));
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let b = egui::Button::new(egui::RichText::new("Make mod zip").font(fb(17.0)).color(Color32::WHITE)).fill(if self.conv.is_some() { GREEN } else { Color32::GRAY }).min_size(vec2(170.0, 38.0)).rounding(8.0);
            if ui.add_enabled(self.conv.is_some(), b).clicked() { self.make_zip(); }
            if ui.button(egui::RichText::new("Open out folder").font(f(14.0))).clicked() { let o = self.root.join("out"); let _ = std::fs::create_dir_all(&o); shell_open(&o); }
        });
    }

    /// the game's own animation of the selected row (made when first needed)
    fn ensure_orig(&mut self) {
        let (fi, s) = (self.file(), self.slot);
        if self.orig.as_ref().map(|x| x.0 == fi && x.1 == s).unwrap_or(false) { return; }
        self.orig = convert::original(&self.hunter, &self.van[fi], s).map(|c| (fi, s, c));
        if let Some((_, _, c)) = &self.orig { self.ot = self.ot.min(c.frames as f64); }
    }
    fn pick_model(&mut self) {
        if let Some(p) = open_dialog("Character mod (.zip, .mod3)\0*.zip;*.mod3\0\0", "Pick a character armour mod zip to show on the preview").into_iter().next() {
            self.status = match self.set_model(&p) { Ok(s) => (s, false), Err(e) => (format!("{}: {}", p.file_name().unwrap().to_string_lossy(), e), true) };
        }
    }
    fn showing_orig(&self) -> bool { self.show_orig || self.conv.is_none() }

    fn preview(&mut self, ui: &mut egui::Ui) {
        self.ensure_orig();
        let full = ui.available_rect_before_wrap();
        // which animation: the user's dance or the game's original of the selected row
        let n = self.lists[self.kind].iter().position(|&x| x == self.slot).map(|i| i + 1).unwrap_or(0);
        let nm = self.slot_name(self.slot);
        let orig_label = if !nm.is_empty() { format!("Game's original: {}", nm) } else { format!("Game's original: {} #{}{}", KINDS[self.kind].word, n, if nm.is_empty() { String::new() } else { format!(" · {}", nm) }) };
        let top = Rect::from_min_max(full.min, pos2(full.max.x, full.min.y + 40.0));
        let mut tu = ui.new_child(egui::UiBuilder::new().max_rect(top).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let orig_on = self.showing_orig();
        if tu.add_enabled(self.conv.is_some(), egui::SelectableLabel::new(!orig_on, egui::RichText::new("Your dance").font(fb(15.0)))).clicked() { self.show_orig = false; }
        if tu.add(egui::SelectableLabel::new(orig_on, egui::RichText::new(orig_label).font(fb(15.0)))).clicked() { self.show_orig = true; }
        tu.add_space(10.0);
        tu.label(egui::RichText::new("Show:").font(f(14.0)).color(SUB));
        for (v, t) in [(0u8, "Stick figure"), (1, "Male (Admiral)"), (2, "Female (Handler)")] {
            if tu.selectable_label(self.saved.view == v, egui::RichText::new(t).font(f(14.0))).clicked() { self.saved.view = v; self.save(); }
        }
        let cname = self.body.as_ref().map(|m| { let n: String = m.name.chars().take(10).collect(); if m.name.chars().count() > 10 { format!("{}...", n) } else { n } }).unwrap_or("Character ...".into());
        if tu.selectable_label(self.saved.view == 3 && self.body.is_some(), egui::RichText::new(cname).font(f(14.0))).on_hover_text(self.body.as_ref().map(|m| m.name.clone()).unwrap_or("pick a character armour mod zip".into())).clicked() {
            if self.body.is_some() { self.saved.view = 3; self.save(); } else { self.pick_model(); }
        }
        let mut pick: Option<PathBuf> = None; let mut other = false;
        tu.menu_button(egui::RichText::new("Characters ...").font(f(14.0)), |mu| {
            if self.chars.is_none() { self.chars = Some(find_characters(self.saved.model.as_deref())); }
            let list = self.chars.as_ref().unwrap();
            if list.is_empty() { mu.label(egui::RichText::new("No character mods found in the mod manager folder.").font(f(13.0)).color(SUB)); }
            egui::ScrollArea::vertical().max_height(420.0).show(mu, |su| {
                for (n, p) in list { if su.button(egui::RichText::new(n).font(f(14.0))).clicked() { pick = Some(p.clone()); su.close_menu(); } }
            });
            mu.separator();
            if mu.button(egui::RichText::new("Other zip or .mod3 ...").font(f(14.0))).clicked() { other = true; mu.close_menu(); }
            mu.label(egui::RichText::new("or drop your own model (zip, folder or .mod3) on the window").font(f(12.0)).color(SUB));
            if mu.button(egui::RichText::new("Look again").font(f(13.0))).clicked() { self.chars = None; }
        }).response.on_hover_text("character armour mods from your mod manager (MHW ModManagerData / ModsCache and the folder of the last one you picked)");
        if let Some(p) = pick { self.status = match self.set_model(&p) { Ok(s) => (s, false), Err(e) => (format!("{}: {}", p.file_name().unwrap().to_string_lossy(), e), true) }; }
        if other { self.pick_model(); }
        let full = Rect::from_min_max(pos2(full.min.x, full.min.y + 46.0), full.max);
        let bar_h = 64.0 + 92.0 + 70.0;
        let view = Rect::from_min_max(full.min, pos2(full.max.x, full.max.y - bar_h));
        let resp = ui.allocate_rect(view, Sense::click_and_drag());
        if resp.dragged_by(egui::PointerButton::Primary) { let d = resp.drag_delta(); self.yaw += d.x * 0.01; self.pitch = (self.pitch + d.y * 0.005).clamp(-0.6, 1.2); }
        // right or middle drag moves the camera, the wheel zooms toward the mouse, double-click resets
        if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) { self.pan += resp.drag_delta(); }
        if resp.double_clicked() { self.zoom = 1.0; self.pan = egui::Vec2::ZERO; }
        if resp.hovered() {
            let (dy, zd) = ui.input(|i| (i.raw_scroll_delta.y, i.zoom_delta()));
            let mut fz = (dy * 0.0015).exp() * zd;
            if fz != 1.0 {
                let z2 = (self.zoom * fz).clamp(0.3, 12.0); fz = z2 / self.zoom;
                if let Some(m) = resp.hover_pos() { let mc = m - view.center(); self.pan = mc - (mc - self.pan) * fz; }
                self.zoom = z2;
            }
        }
        let p = ui.painter_at(view);
        p.rect_filled(view, Rounding::same(10.0), PANEL);
        let c = if orig_on { self.orig.as_ref().map(|x| &x.2) } else { self.conv.as_ref() };
        let Some(c) = c else {
            p.text(view.center(), Align2::CENTER_CENTER, "This entry has no animation to show.
Drop an MMD dance (.vmd) or pose (.vpd) to see it on the hunter", fb(20.0), SUB);
            return;
        };
        let now_t = if orig_on { self.ot } else { self.t };
        let k = ((now_t / 2.0).floor() as usize).min(c.poses.len() - 1);
        let hp = &c.poses[k];
        let (cy, sy, cp, sp) = (self.yaw.cos(), self.yaw.sin(), self.pitch.cos(), self.pitch.sin());
        let mut scale = view.height() / 260.0;
        let mut org = pos2(view.center().x, view.bottom() - 40.0);
        let showing_model = self.saved.view != 0 && (self.saved.view != 3 || self.body.is_some());
        if self.closeup && showing_model {
            // the head fills the view
            if let Some(hi) = self.hunter.index_of(4) {
                let hd = crate::math::add(hp.wp[hi], hp.wr[hi].rot([0.0, 8.0, 0.0]));
                scale = view.height() / 38.0;
                let (x, y, z) = (hd[0] as f32, hd[1] as f32, hd[2] as f32);
                let x1 = x * cy + z * sy; let z1 = -x * sy + z * cy; let y1 = y * cp - z1 * sp;
                org = pos2(view.center().x - x1 * scale, view.center().y + y1 * scale);
            }
        }
        // camera zoom / move (around the view centre)
        let vc = view.center();
        scale *= self.zoom;
        org = vc + (org - vc) * self.zoom + self.pan;
        // the face showing now (hovering a face in the list previews it)
        let (fid, since) = crate::faces::id_at(&c.faces, now_t);
        let fpose = self.facelib.pose(self.face_hover.unwrap_or(fid), if self.face_hover.is_some() { 0.0 } else { since });
        let proj = |w: [f64; 3]| -> Pos2 {
            let (x, y, z) = (w[0] as f32, w[1] as f32, w[2] as f32);
            let x1 = x * cy + z * sy; let z1 = -x * sy + z * cy;
            let y1 = y * cp - z1 * sp;
            pos2(org.x + x1 * scale, org.y - y1 * scale)
        };
        // floor grid
        if !(self.closeup && showing_model) { for i in -4..=4 {
            let a = i as f64 * 50.0;
            p.line_segment([proj([a, 0.0, -200.0]), proj([a, 0.0, 200.0])], Stroke::new(1.0f32, Color32::from_rgb(0xD5, 0xDF, 0xE8)));
            p.line_segment([proj([-200.0, 0.0, a]), proj([200.0, 0.0, a])], Stroke::new(1.0f32, Color32::from_rgb(0xD5, 0xDF, 0xE8)));
        } }
        p.line_segment([proj([0.0, 0.0, 0.0]), proj([0.0, 0.0, 60.0])], Stroke::new(2.0f32, Color32::from_rgb(0xB0, 0xC4, 0xD4)));
        if (self.saved.view == 1 || self.saved.view == 2) && self.npc.as_ref().map(|x| x.0 != self.saved.view).unwrap_or(true) { self.npc = Some((self.saved.view, crate::model::Model::builtin(&self.hunter, self.saved.view))); }
        let shown = match self.saved.view { 1 | 2 => self.npc.as_ref().map(|x| &x.1), 3 => self.body.as_ref(), _ => None };
        let as_model = shown.is_some();
        let h = &self.hunter;
        if let Some(m) = shown {
            let lt = norm([-0.4, 0.7, 0.6]);
            // colour textures go to the GPU once
            {
                let mut hs = m.handles.borrow_mut();
                for (i, im) in m.texs.iter().enumerate() {
                    if hs[i].is_none() { hs[i] = Some(ui.ctx().load_texture(format!("{}_{}", m.name, i), egui::ColorImage::from_rgba_unmultiplied([im.w, im.h], &im.rgba), egui::TextureOptions::LINEAR)); }
                }
            }
            let hs = m.handles.borrow();
            let vs = |v: [f32; 3]| { let (x, y, z) = (v[0], v[1], v[2]); let x1 = x * cy + z * sy; let z1 = -x * sy + z * cy; [x1, y * cp - z1 * sp, z1 * cp + y * sp] };
            let lt32 = [lt[0] as f32, lt[1] as f32, lt[2] as f32];
            let mut tri: Vec<(f32, [Pos2; 3], [Color32; 3], [[f32; 2]; 3], egui::TextureId)> = m.posed(h, hp, &fpose).into_iter().map(|t| {
                let tid = hs.get(t.tex as usize).and_then(|x| x.as_ref()).map(|x| x.id()).unwrap_or_default();
                let base = if tid == egui::TextureId::default() { PALETTE[(t.class as usize).min(PALETTE.len() - 1)] } else { (255, 255, 255) };
                let mut cols = [Color32::WHITE; 3]; let mut d = 0.0;
                for k in 0..3 {
                    let nv = vs(t.n[k]);
                    let l = nv[0] * lt32[0] + nv[1] * lt32[1] + nv[2] * lt32[2];
                    let shade = 0.42 + 0.58 * l.abs();
                    cols[k] = Color32::from_rgb((base.0 as f32 * shade) as u8, (base.1 as f32 * shade) as u8, (base.2 as f32 * shade) as u8);
                    d += vs(t.p[k])[2];
                }
                let w = |v: [f32; 3]| [v[0] as f64, v[1] as f64, v[2] as f64];
                (d / 3.0, [proj(w(t.p[0])), proj(w(t.p[1])), proj(w(t.p[2]))], cols, t.uv, tid)
            }).collect();
            tri.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
            let mut mesh = egui::Mesh::default();
            for (_, q, cols, uv, tid) in tri {
                if mesh.texture_id != tid || mesh.vertices.len() > 60000 {
                    if !mesh.vertices.is_empty() { p.add(egui::Shape::mesh(std::mem::take(&mut mesh))); }
                    mesh = egui::Mesh::with_texture(tid);
                }
                let i = mesh.vertices.len() as u32;
                for k in 0..3 { mesh.vertices.push(egui::epaint::Vertex { pos: q[k], uv: if tid == egui::TextureId::default() { egui::epaint::WHITE_UV } else { pos2(uv[k][0], uv[k][1]) }, color: cols[k] }); }
                mesh.add_triangle(i, i + 1, i + 2);
            }
            p.add(egui::Shape::mesh(mesh));
        }
        if !as_model { for (i, b) in h.sk.iter().enumerate() {
            let Some(pi) = b.parent else { continue };
            if !draw_bone(b.id) || !draw_bone(h.sk[pi].id) { continue; }
            let col = side(b.id);
            let w = if b.id >= 31 && b.id <= 63 && !(40..=40).contains(&b.id) && b.id != 57 { 2.0f32 } else { 5.0 };
            p.line_segment([proj(hp.wp[pi]), proj(hp.wp[i])], Stroke::new(w, col));
        } }
        if let (false, Some(hi)) = (as_model, h.index_of(4)) {
            let top = crate::math::add(hp.wp[hi], hp.wr[hi].rot([0.0, 9.0, 2.0]));
            p.circle_filled(proj(top), 11.0 * scale, INK);
            let nose = crate::math::add(hp.wp[hi], hp.wr[hi].rot([0.0, 9.0, 14.0]));
            p.line_segment([proj(top), proj(nose)], Stroke::new(3.0f32, RED));
        }
        let hint: String = if as_model { format!("{}    (drag: turn, wheel: zoom, right-drag: move, double-click: reset){}", if orig_on { "The game's own animation for this row" } else { "Hunter preview" }, shown.map(|m| format!("
model: {}  (hair and cloth physics not simulated)", m.name)).unwrap_or_default()) } else if orig_on { "The game's own animation for this row    (drag: turn, wheel: zoom, right-drag: move, double-click: reset)   blue = left, orange = right, red = facing".to_string() } else { "Hunter preview    (drag: turn, wheel: zoom, right-drag: move, double-click: reset)   blue = left side, orange = right side, red = facing".to_string() };
        let g = p.layout_no_wrap(hint, f(13.0), SUB);
        let r = Rect::from_min_size(pos2(view.left() + 12.0, view.top() + 12.0), g.size()).expand(4.0);
        p.rect_filled(r, Rounding::same(4.0), PANEL.gamma_multiply(0.85));
        p.galley(pos2(view.left() + 12.0, view.top() + 12.0), g, SUB);
        if !orig_on && !c.notes.is_empty() { p.text(pos2(view.left() + 12.0, r.bottom() + 6.0), Align2::LEFT_TOP, c.notes.join("\n"), f(12.0), SUB); }

        // play bar
        let bar = Rect::from_min_max(pos2(full.min.x, view.max.y + 8.0), pos2(full.max.x, view.max.y + 8.0 + 40.0));
        let mut ui2 = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if ui2.add(egui::Button::new(egui::RichText::new(if self.playing { "Pause" } else { "Play" }).font(fb(15.0))).min_size(vec2(80.0, 32.0))).clicked() { self.playing = !self.playing; }
        let total = c.frames as f64;
        ui2.spacing_mut().slider_width = bar.width() - 240.0;
        let mut t = now_t;
        if ui2.add(egui::Slider::new(&mut t, 0.0..=total).show_value(false)).changed() { if orig_on { self.ot = t; } else { self.t = t; } }
        ui2.label(egui::RichText::new(format!("{} / {}", secs(t as u32), secs(c.frames))).font(f(15.0)).color(INK));

        // face strip: one block per expression, click to jump there
        let faces = c.faces.clone();
        let frames = c.frames.max(1);
        let strip = Rect::from_min_max(pos2(bar.min.x + 88.0, bar.max.y + 4.0), pos2(bar.min.x + 88.0 + ui2.spacing().slider_width, bar.max.y + 30.0));
        let sresp = ui.allocate_rect(strip, Sense::click_and_drag());
        let sp2 = ui.painter().clone();
        sp2.text(pos2(bar.min.x, strip.center().y), Align2::LEFT_CENTER, "Faces", fb(14.0), INK);
        sp2.rect_filled(strip, Rounding::same(4.0), PANEL);
        // long dances: the strip shows 20 seconds around the play head
        let win = 1200.0f64.min(frames as f64);
        let v0 = (now_t - win / 2.0).clamp(0.0, frames as f64 - win);
        let xat = |fr: f64| strip.left() + (((fr - v0) / win).clamp(0.0, 1.0)) as f32 * strip.width();
        if (frames as f64) > win { sp2.text(pos2(strip.right() + 8.0, strip.center().y), Align2::LEFT_CENTER, format!("{} - {}", secs(v0 as u32), secs((v0 + win) as u32)), f(12.0), SUB); }

        let ev: Vec<(u32, u32)> = if faces.is_empty() { vec![(0, 125)] } else { faces.clone() };
        for (i, &(f0, id)) in ev.iter().enumerate() {
            let f1 = ev.get(i + 1).map(|x| x.0).unwrap_or(frames);
            if (f1 as f64) < v0 || (f0 as f64) > v0 + win { continue; }
            let r = Rect::from_min_max(pos2(xat(f0 as f64), strip.top()), pos2(xat(f1 as f64).max(xat(f0 as f64) + 1.0), strip.bottom()));
            let col = face_col(id);
            sp2.rect_filled(r.shrink2(vec2(0.5, 0.0)), Rounding::same(3.0), col);
            if r.width() > 28.0 {
                let nm = crate::faces::face_name(id);
                let txt = if nm.is_empty() || r.width() < 90.0 { format!("{}", id) } else { format!("{} {}", id, nm) };
                sp2.with_clip_rect(r).text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, txt, f(12.0), INK);
            }
        }
        sp2.line_segment([pos2(xat(now_t), strip.top() - 3.0), pos2(xat(now_t), strip.bottom() + 3.0)], Stroke::new(2.0f32, RED));
        if let Some(pt) = sresp.interact_pointer_pos() { if sresp.clicked() || sresp.dragged() {
            let fr = (v0 + ((pt.x - strip.left()) / strip.width()).clamp(0.0, 1.0) as f64 * win).round();
            if orig_on { self.ot = fr; } else { self.t = fr; } self.playing = false;
        } }

        // face editing (your dance only)
        let row = Rect::from_min_max(pos2(bar.min.x, strip.bottom() + 6.0), pos2(full.max.x, strip.bottom() + 40.0));
        let mut ui3 = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let cur = crate::faces::id_at(&faces, now_t).0;
        self.face_hover = None;
        if orig_on {
            ui3.label(egui::RichText::new(format!("Face now: {}  (the game's own; switch to \"Your dance\" to edit faces)", face_label(cur))).font(f(14.0)).color(SUB));
        } else {
            ui3.label(egui::RichText::new("Face here:").font(f(14.0)).color(SUB));
            let mut pick: Option<u32> = None;
            egui::ComboBox::from_id_salt("face_pick").width(230.0).selected_text(face_label(cur)).height(420.0).show_ui(&mut ui3, |ui| {
                for &id in &self.facelib.ids {
                    let r = ui.selectable_label(id == cur, face_label(id));
                    if r.hovered() { self.face_hover = Some(id); }
                    if r.clicked() { pick = Some(id); }
                }
            });
            let fnow = ((now_t / 2.0).round() * 2.0) as u32;
            if let Some(id) = pick {
                // change from here on: until the next change
                let mut ev = faces.clone();
                if ev.is_empty() { ev.push((0, 125)); }
                match ev.iter().position(|x| x.0 == fnow) { Some(i) => ev[i].1 = id, None => { let i = ev.partition_point(|x| x.0 < fnow); ev.insert(i, (fnow, id)); } }
                ev.dedup_by(|b, a| a.1 == b.1);
                if let Some(c) = &mut self.conv { c.set_faces(ev); }
                self.face_edited = true;
            }
            let at = faces.iter().position(|x| x.0 == fnow && x.0 > 0);
            let prev_change = faces.iter().rposition(|x| x.0 > 0 && (x.0 as f64) <= now_t);
            if ui3.add_enabled(prev_change.is_some(), egui::Button::new(egui::RichText::new("Remove this change").font(f(14.0)))).on_hover_text("the face before it carries on").clicked() {
                let mut ev = faces.clone(); ev.remove(at.or(prev_change).unwrap()); ev.dedup_by(|b, a| a.1 == b.1);
                if let Some(c) = &mut self.conv { c.set_faces(ev); } self.face_edited = true;
            }
            if ui3.add_enabled(self.face_edited, egui::Button::new(egui::RichText::new("Automatic faces").font(f(14.0)))).on_hover_text("drop your changes and use the faces made from the MMD face keys").clicked() { self.face_edited = false; self.dirty = true; }
            if ui3.button(egui::RichText::new("Face rules ...").font(f(14.0))).on_hover_text("which game face each MMD face becomes").clicked() { self.rules_open = !self.rules_open; }
        }
        ui3.add_space(8.0);
        ui3.add_enabled_ui(showing_model, |ui| { ui.checkbox(&mut self.closeup, egui::RichText::new("Face close-up").font(f(14.0))); });

        // sounds (your dance only): strip with one bar per sound, then the buttons
        if orig_on { return; }
        let sstrip = Rect::from_min_max(pos2(strip.left(), row.bottom() + 6.0), pos2(strip.right(), row.bottom() + 30.0));
        let sr = ui.allocate_rect(sstrip, Sense::click_and_drag());
        sp2.text(pos2(bar.min.x, sstrip.center().y), Align2::LEFT_CENTER, "Sounds", fb(14.0), INK);
        sp2.rect_filled(sstrip, Rounding::same(4.0), PANEL);
        let rows = self.sounds.len().max(1) as f32;
        let mut bars: Vec<(usize, Rect)> = vec![];
        for (k, (clip, f0)) in self.sounds.iter().enumerate() {
            let f1 = *f0 as f64 + clip.secs() * 60.0;
            if f1 < v0 || (*f0 as f64) > v0 + win { continue; }
            let h = sstrip.height() / rows;
            let r = Rect::from_min_max(pos2(xat(*f0 as f64), sstrip.top() + h * k as f32), pos2(xat(f1).max(xat(*f0 as f64) + 2.0), sstrip.top() + h * (k + 1) as f32));
            bars.push((k, r));
            let dragged = self.snd_drag.map(|d| d.0) == Some(k);
            if dragged { sp2.rect_stroke(r, Rounding::same(3.0), Stroke::new(2.0f32, INK)); }
            sp2.rect_filled(r.shrink2(vec2(0.5, 0.5)), Rounding::same(3.0), [Color32::from_rgb(0xA8, 0xD8, 0xF0), Color32::from_rgb(0xC8, 0xE6, 0xB4), Color32::from_rgb(0xF6, 0xD2, 0xA8), Color32::from_rgb(0xE0, 0xC4, 0xF0), Color32::from_rgb(0xF4, 0xB8, 0xC0)][k % 5]);
            if r.width() > 40.0 && h >= 12.0 { sp2.with_clip_rect(r).text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, &clip.name, f(11.0), INK); }
        }
        sp2.line_segment([pos2(xat(now_t), sstrip.top() - 3.0), pos2(xat(now_t), sstrip.bottom() + 3.0)], Stroke::new(2.0f32, RED));
        // drag a sound bar to move it in time; click or drag empty space to move the play head
        let fr_at = |x: f32| v0 + ((x - sstrip.left()) / sstrip.width()) as f64 * win;
        if let Some(hp) = sr.hover_pos() { if bars.iter().any(|(_, r)| r.contains(hp)) { ui.ctx().set_cursor_icon(if self.snd_drag.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab }); } }
        if sr.drag_started() {
            if let Some(pt) = sr.interact_pointer_pos() {
                self.snd_drag = bars.iter().rev().find(|(_, r)| r.contains(pt)).map(|(k, _)| (*k, fr_at(pt.x) - self.sounds[*k].1 as f64));
            }
        }
        if !sr.dragged() && !sr.drag_started() { if let Some((k, _)) = self.snd_drag.take() { if k < self.sounds.len() { self.status = (format!("Sound \"{}\" now starts at {}.", self.sounds[k].0.name, secs(self.sounds[k].1)), false); } } }
        if let (Some((k, off)), Some(pt)) = (self.snd_drag, sr.interact_pointer_pos()) {
            if k < self.sounds.len() { self.sounds[k].1 = (fr_at(pt.x) - off).round().max(1.0) as u32; self.playing = false; }
        } else if let Some(pt) = sr.interact_pointer_pos() { if sr.clicked() || sr.dragged() {
            self.t = fr_at(pt.x).clamp(v0, v0 + win).round(); self.playing = false;
        } }
        let srow = Rect::from_min_max(pos2(bar.min.x, sstrip.bottom() + 6.0), pos2(full.max.x, sstrip.bottom() + 40.0));
        let mut ui4 = ui.new_child(egui::UiBuilder::new().max_rect(srow).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let fnow = (now_t.round() as u32).max(1);
        if ui4.add_enabled(self.sounds.len() < crate::sound::MAX_SOUNDS, egui::Button::new(egui::RichText::new("Add sound ...").font(f(14.0))))
            .on_hover_text("a sound or song that starts at the play head (.wav; mp3 / ogg / flac too if ffmpeg is installed). Up to 5 per gesture.").clicked() {
            if let Some(p) = open_dialog("Sound\0*.wav;*.mp3;*.ogg;*.flac;*.m4a;*.aac;*.opus;*.wma\0\0", "Pick a sound to play in the gesture").into_iter().next() {
                match crate::sound::load(&p) {
                    Ok(cl) => { self.status = (format!("Sound \"{}\" ({}) starts at {}.", cl.name, secs((cl.secs() * 60.0) as u32), secs(fnow)), false); self.sounds.push((cl, fnow)); }
                    Err(e) => self.status = (format!("Cannot use that sound: {}", e), true),
                }
            }
        }
        // the sound under the play head (else the last one)
        let under = self.sounds.iter().rposition(|(c, f0)| (*f0 as f64) <= now_t && now_t <= *f0 as f64 + c.secs() * 60.0).or(self.sounds.len().checked_sub(1));
        if ui4.add_enabled(under.is_some(), egui::Button::new(egui::RichText::new("Start it here").font(f(14.0)))).on_hover_text("move the sound under the play head (or the last one) so it starts at the play head").clicked() {
            if let Some(i) = under { self.sounds[i].1 = fnow; }
        }
        if ui4.add_enabled(under.is_some(), egui::Button::new(egui::RichText::new("Remove sound").font(f(14.0)))).on_hover_text("remove the sound under the play head (or the last one)").clicked() {
            if let Some(i) = under { self.sounds.remove(i); }
        }
        let txt = if self.sounds.is_empty() { "No sounds. The game's own gesture sounds play.".to_string() } else {
            self.sounds.iter().map(|(c, f0)| format!("{} ({}, from {})", c.name, secs((c.secs() * 60.0) as u32), secs(*f0))).collect::<Vec<_>>().join(",  ")
        };
        ui4.label(egui::RichText::new(txt).font(f(13.0)).color(SUB));
    }

    fn rules_window(&mut self, ctx: &egui::Context) {
        if !self.rules_open { return; }
        let mut open = true; let mut changed = false;
        egui::Window::new("Face rules: MMD face -> game face").open(&mut open).resizable(false).collapsible(false).show(ctx, |ui| {
            ui.label(egui::RichText::new("Checked from the top: the first MMD face that is on picks the game face.").font(f(13.0)).color(SUB));
            egui::Grid::new("rules").num_columns(2).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
                for (i, (what, _)) in crate::faces::RULES.iter().enumerate() {
                    ui.label(egui::RichText::new(*what).font(f(14.0)));
                    let cur = self.saved.face_map[i];
                    egui::ComboBox::from_id_salt(("rule", i)).width(230.0).height(420.0).selected_text(face_label(cur)).show_ui(ui, |ui| {
                        for &id in &self.facelib.ids {
                            let r = ui.selectable_label(id == cur, face_label(id));
                            if r.hovered() { self.face_hover = Some(id); }
                            if r.clicked() { self.saved.face_map[i] = id; changed = true; }
                        }
                    });
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Back to the defaults").clicked() { self.saved.face_map = crate::faces::default_map(); changed = true; }
                if self.face_edited { ui.label(egui::RichText::new("Changing a rule redoes the faces and drops your own face changes.").font(f(12.0)).color(SUB)); }
            });
        });
        if changed { self.face_edited = false; self.dirty = true; self.save(); }
        if !open { self.rules_open = false; }
    }
}

fn face_label(id: u32) -> String { let n = crate::faces::face_name(id); if n.is_empty() { format!("face {}", id) } else { format!("{}  ·  {}", id, n) } }
fn face_col(id: u32) -> Color32 {
    let h = (id.wrapping_mul(2654435761) >> 8) as u8;
    let pal = [(255, 221, 214), (214, 234, 255), (220, 245, 214), (255, 240, 200), (236, 222, 255), (210, 243, 240)];
    let p = pal[h as usize % pal.len()];
    if id == 125 { Color32::from_rgb(232, 236, 240) } else { Color32::from_rgb(p.0, p.1, p.2) }
}

/// outfit, skin, hair, eyes
const PALETTE: [(u8, u8, u8); 4] = [(196, 208, 226), (246, 218, 198), (150, 160, 190), (70, 80, 110)];
fn draw_bone(id: i32) -> bool { (0..=63).contains(&id) && id != 30 && id != 47 }
fn side(id: i32) -> Color32 { match id { 5..=8 | 14..=17 | 31..=46 => LEFT, 9..=12 | 18..=21 | 48..=63 => RIGHT, _ => INK } }
fn secs(game_frames: u32) -> String { let s = game_frames / 60; format!("{}:{:02}", s / 60, s % 60) }
fn clean_name(s: &str) -> String {
    let t: String = s.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    let t = t.trim().trim_end_matches('.').to_string();
    if t.is_empty() { "Dance".into() } else { t }
}

/// the gesture and pose files of a pack (a zip, or one .lmt); files the pack lacks stay the game's own
/// every entry the pack changed must read, so a damaged pack is refused now instead of showing broken rows
fn check_pack(l: &lmt::Lmt, van: &lmt::Lmt) -> Result<(), String> {
    for i in 0..l.offsets.len() { if l.offsets[i] != van.offsets[i] { l.entry(i)?; } }
    Ok(())
}

/// a .vmd with body motion (not only face keys or a camera)
fn has_body(v: &vmd::Vmd) -> bool {
    ["センター", "上半身", "下半身", "左足ＩＫ", "右足ＩＫ", "左腕", "右腕"].iter().any(|n| v.bones.get(*n).map(|k| k.len() > 1).unwrap_or(false))
}

/// a zip with MMD motion in it (and no game motion or model files): a downloaded dance
fn is_dance_zip(p: &Path) -> bool {
    let names: Vec<String> = crate::zipw::names(p).iter().map(|n| n.to_lowercase()).collect();
    names.iter().any(|n| n.ends_with(".vmd") || n.ends_with(".vpd")) && !names.iter().any(|n| n.ends_with(".lmt") || n.ends_with(".mod3"))
}

fn read_base(p: &Path, van: &[lmt::Lmt]) -> Result<Vec<lmt::Lmt>, String> {
    let d = std::fs::read(p).map_err(|e| e.to_string())?;
    let mut out: Vec<lmt::Lmt> = van.iter().map(|l| lmt::Lmt::read(l.data.clone()).unwrap()).collect();
    let mut found = false;
    if d.starts_with(b"LMT") {
        let l = lmt::Lmt::read(d)?;
        let name = p.file_name().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        let k = FILES.iter().position(|k| k.tail.ends_with(&name)).or_else(|| van.iter().position(|v| v.offsets.len() == l.offsets.len())).ok_or("not the hunter gesture or pose file")?;
        if l.offsets.len() != van[k].offsets.len() { return Err("not the hunter gesture or pose file".into()); }
        check_pack(&l, &van[k])?;
        out[k] = l; found = true;
    } else {
        for (n, data) in zipw::read_zip(&d)? {
            if let Some(k) = FILES.iter().position(|k| n.to_lowercase().ends_with(k.tail)) {
                let l = lmt::Lmt::read(data)?;
                if l.offsets.len() != van[k].offsets.len() { return Err(format!("{} is not the game's file", k)); }
                check_pack(&l, &van[k])?;
                out[k] = l; found = true;
            }
        }
    }
    if !found { return Err("no hunter gesture or pose file inside".into()); }
    Ok(out)
}

impl eframe::App for App {
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] { [1.0, 1.0, 1.0, 1.0] }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() { self.open_files(dropped); }
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        self.reconvert();
        // hear the sounds: while your dance plays, the dance follows the sound clock; a jump, pause or sound change restarts it
        let hear = !self.audio_off && self.playing && !self.showing_orig() && !self.sounds.is_empty() && self.conv.is_some();
        if hear {
            let frames = self.conv.as_ref().map(|c| c.frames as f64).unwrap_or(0.0);
            let sig = self.sounds.iter().fold(1469598103934665603u64, |h, (c, f0)| (h ^ (*f0 as u64) ^ ((c.pcm.len() as u64) << 20)).wrapping_mul(1099511628211));
            let restart = match &self.audio { None => true, Some((_, _, _, last, s)) => (self.t - last).abs() > 0.5 || *s != sig };
            if restart {
                self.audio = None;
                let t0 = self.t.min(frames);
                if t0 < frames - 1.0 { match crate::sound::Out::play(crate::sound::mix(&self.sounds, t0, frames)) { Some(o) => self.audio = Some((o, t0, std::time::Instant::now(), t0, sig)), None => { self.audio_off = true; self.status = ("Can't play sounds here (no sound output found). The zip still gets them.".into(), true); } } }
            } else if let Some(a) = &mut self.audio {
                let nt = a.1 + a.2.elapsed().as_secs_f64() * 60.0;
                self.t = if nt > frames { 0.0 } else { nt };
                a.3 = if nt > frames { -1.0 } else { self.t };
            }
            if self.audio.is_some() { ctx.request_repaint(); }
        } else { self.audio = None; }
        if self.playing && !(hear && self.audio.is_some()) {
            let dt = ctx.input(|i| i.stable_dt).min(0.1) as f64 * 60.0;
            if self.showing_orig() { if let Some((_, _, c)) = &self.orig { self.ot += dt; if self.ot > c.frames as f64 { self.ot = 0.0; } ctx.request_repaint(); } }
            else if let Some(c) = &self.conv { self.t += dt; if self.t > c.frames as f64 { self.t = 0.0; } ctx.request_repaint(); }
        }
        egui::TopBottomPanel::bottom("status").exact_height(34.0).frame(egui::Frame::none().fill(PANEL).inner_margin(egui::Margin::symmetric(14.0, 6.0))).show(ctx, |ui| {
            let (s, err) = &self.status;
            ui.label(egui::RichText::new(if s.is_empty() { "Ready." } else { s }).font(f(14.0)).color(if *err { RED } else { INK }));
        });
        egui::SidePanel::left("left").exact_width(440.0).resizable(false).frame(egui::Frame::none().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(16.0, 8.0))).show(ctx, |ui| self.left(ui));
        egui::CentralPanel::default().frame(egui::Frame::none().fill(Color32::WHITE).inner_margin(egui::Margin::same(12.0))).show(ctx, |ui| self.preview(ui));
        self.rules_window(ctx);
        if hovering {
            let r = ctx.screen_rect();
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("drop")));
            p.rect_filled(r, Rounding::ZERO, Color32::from_rgba_unmultiplied(11, 110, 168, 170));
            p.text(r.center(), Align2::CENTER_CENTER, "Drop the MMD dance (.vmd) or pose (.vpd)\n(also your own MHW character mod: .zip, folder or .mod3;\na face .vmd, a .pmx model or a dance-pack .zip)", fb(24.0), Color32::WHITE);
        }
        // picture for review (--shot)
        if let Some((file, frames, asked)) = self.shot.clone() {
            if self.shot_zip && frames == 5 { self.make_zip(); }
            if !asked && frames > 15 { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot); self.shot = Some((file.clone(), frames + 1, true)); } else { self.shot = Some((file.clone(), frames + 1, asked)); }
            for e in ctx.input(|i| i.raw.events.clone()) {
                if let egui::Event::Screenshot { image, .. } = e {
                    if let Some(im) = image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, image.as_raw().to_vec()) { let _ = im.save(&file); }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            ctx.request_repaint();
        }
    }
}

pub fn set_time(app: &mut App, t: f64) { app.t = t; app.ot = t; app.playing = false; }
pub fn set_yaw(app: &mut App, y: f32) { app.yaw = y; }
pub fn set_closeup(app: &mut App) { app.closeup = true; }
pub fn set_zoom(app: &mut App, z: f32) { app.zoom = z.clamp(0.3, 12.0); }
pub fn add_sound_cli(app: &mut App, p: &std::path::Path, frame: u32) { match crate::sound::load(p) { Ok(c) => app.sounds.push((c, frame.max(1))), Err(e) => eprintln!("sound: {}", e) } }
pub fn set_view(app: &mut App, v: u8) { app.saved.view = v.min(3); }
/// character armour mod zips: the mod manager's ModsCache in each Steam library, and the folder of the last picked model
pub fn find_characters(last: Option<&str>) -> Vec<(String, PathBuf)> {
    let mut dirs: Vec<PathBuf> = vec![];
    let mut steam: Vec<PathBuf> = steam_path().into_iter().collect();
    for d in [r"C:\Program Files (x86)\Steam", r"C:\Program Files\Steam"] { let d = PathBuf::from(d); if !steam.contains(&d) { steam.push(d); } }
    for s in steam.clone() {
        if let Ok(t) = std::fs::read_to_string(s.join("steamapps").join("libraryfolders.vdf")) {
            for l in t.lines() { let l = l.trim(); if let Some(r) = l.strip_prefix("\"path\"") { let p = r.trim().trim_matches('"').replace("\\\\", "\\"); steam.push(PathBuf::from(p)); } }
        }
    }
    // the registry and libraryfolders.vdf name the same folders in other letter cases
    let mut seen = std::collections::HashSet::new();
    steam.retain(|p| seen.insert(p.to_string_lossy().to_lowercase().trim_end_matches(['/', '\\']).to_string()));
    for s in steam { dirs.push(s.join("steamapps").join("common").join("Monster Hunter World").join("ModManagerData").join("ModsCache")); }
    if let Some(l) = last { if let Some(p) = Path::new(l).parent() { dirs.push(p.to_path_buf()); } }
    let mut out: Vec<(String, PathBuf)> = vec![];
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if !p.extension().map(|x| x.eq_ignore_ascii_case("zip")).unwrap_or(false) || out.iter().any(|x| x.1 == p) { continue; }
            let body = crate::zipw::names(&p).iter().any(|n| { let n = n.to_lowercase(); (n.contains("pl/f_equip/") || n.contains("pl/m_equip/")) && n.ends_with(".mod3") && !n.contains("/otomo/") });
            if !body { continue; }
            let stem = p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            out.push((stem.trim_end_matches("_test").to_string(), p));
        }
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase())); out
}

pub fn set_model_cli(app: &mut App, p: &Path) { if let Err(e) = app.set_model(p) { eprintln!("{}", e); } }

/// light theme used by every screen
fn look(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = Color32::WHITE;
    style.visuals.selection.bg_fill = SKY;
    style.spacing.item_spacing = vec2(8.0, 6.0);
    style.spacing.button_padding = vec2(10.0, 5.0);
    ctx.set_style(style);
}

pub fn fonts(ctx: &egui::Context) {
    let mut fd = egui::FontDefinitions::default();
    let win = std::env::var("WINDIR").unwrap_or("C:\\Windows".into());
    let load = |n: &str| std::fs::read(Path::new(&win).join("Fonts").join(n)).ok();
    if let Some(d) = load("segoeui.ttf") { fd.font_data.insert("ui".into(), egui::FontData::from_owned(d)); fd.families.entry(FontFamily::Proportional).or_default().insert(0, "ui".into()); }
    // Japanese file / model names
    if let Some(d) = load("YuGothM.ttc").or_else(|| load("msgothic.ttc")).or_else(|| load("meiryo.ttc")) { fd.font_data.insert("jp".into(), egui::FontData::from_owned(d).tweak(egui::FontTweak { scale: 1.12, y_offset_factor: 0.16, ..Default::default() })); fd.families.entry(FontFamily::Proportional).or_default().push("jp".into()); }
    let bold = load("seguisb.ttf").or_else(|| load("segoeuib.ttf"));
    let base = fd.families[&FontFamily::Proportional].clone();
    let v = fd.families.entry(FontFamily::Name("bold".into())).or_default();
    if let Some(d) = bold { fd.font_data.insert("bold".into(), egui::FontData::from_owned(d)); v.push("bold".into()); }
    let v = fd.families.get_mut(&FontFamily::Name("bold".into())).unwrap();
    for b in base { if !v.contains(&b) { v.push(b); } }
    ctx.set_fonts(fd);
}

#[link(name = "shell32")]
extern "system" { fn ShellExecuteW(h: *mut std::ffi::c_void, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> *mut std::ffi::c_void; }
pub fn shell_open(p: &Path) {
    use std::os::windows::ffi::OsStrExt;
    if !p.exists() { return; }
    let w: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
    let op: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), w.as_ptr(), std::ptr::null(), std::ptr::null(), 1); }
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32, hwnd_owner: *mut std::ffi::c_void, h_instance: *mut std::ffi::c_void, lpstr_filter: *const u16, lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32, n_filter_index: u32, lpstr_file: *mut u16, n_max_file: u32, lpstr_file_title: *mut u16, n_max_file_title: u32,
    lpstr_initial_dir: *const u16, lpstr_title: *const u16, flags: u32, n_file_offset: u16, n_file_extension: u16, lpstr_def_ext: *const u16,
    l_cust_data: isize, lpfn_hook: *mut std::ffi::c_void, lp_template_name: *const u16, pv_reserved: *mut std::ffi::c_void, dw_reserved: u32, flags_ex: u32,
}
#[link(name = "comdlg32")]
extern "system" { fn GetOpenFileNameW(p: *mut OpenFileNameW) -> i32; }

fn open_dialog(filter: &str, title: &str) -> Vec<PathBuf> {
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let title: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    let mut buf = vec![0u16; 65536];
    let mut o = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32, hwnd_owner: std::ptr::null_mut(), h_instance: std::ptr::null_mut(), lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(), n_max_cust_filter: 0, n_filter_index: 1, lpstr_file: buf.as_mut_ptr(), n_max_file: buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(), n_max_file_title: 0, lpstr_initial_dir: std::ptr::null(), lpstr_title: title.as_ptr(),
        flags: 0x0008_0000 | 0x0000_0200 | 0x0000_1000 | 0x0000_0800 | 0x0000_0008,
        n_file_offset: 0, n_file_extension: 0, lpstr_def_ext: std::ptr::null(), l_cust_data: 0, lpfn_hook: std::ptr::null_mut(), lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(), dw_reserved: 0, flags_ex: 0,
    };
    if unsafe { GetOpenFileNameW(&mut o) } == 0 { return vec![]; }
    let parts: Vec<String> = buf.split(|&c| c == 0).take_while(|s| !s.is_empty()).map(String::from_utf16_lossy).collect();
    match parts.len() { 0 => vec![], 1 => vec![PathBuf::from(&parts[0])], _ => parts[1..].iter().map(|n| Path::new(&parts[0]).join(n)).collect() }
}


#[link(name = "advapi32")]
extern "system" { fn RegGetValueW(key: isize, sub: *const u16, value: *const u16, flags: u32, ty: *mut u32, data: *mut u16, len: *mut u32) -> i32; }

/// Steam's install folder from the registry (HKCU\Software\Valve\Steam, SteamPath)
fn steam_path() -> Option<PathBuf> {
    let w = |s: &str| -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() };
    let (sub, val) = (w("Software\\Valve\\Steam"), w("SteamPath"));
    let mut buf = vec![0u16; 1024]; let mut len = (buf.len() * 2) as u32;
    // SAFETY: buf is `len` bytes long and outlives the call; HKEY_CURRENT_USER is the sign-extended 0x80000001; RRF_RT_REG_SZ = 2
    let r = unsafe { RegGetValueW(0x8000_0001u32 as i32 as isize, sub.as_ptr(), val.as_ptr(), 2, std::ptr::null_mut(), buf.as_mut_ptr(), &mut len) };
    if r != 0 { return None; }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(0);
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..n]).replace('/', "\\")))
}
