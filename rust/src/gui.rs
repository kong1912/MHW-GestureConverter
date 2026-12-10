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

/// one gesture going into the zip (the list of several, or the one on screen)
pub struct Job { file: usize, kind: usize, slot: usize, frames: u32, loop_frame: i32, tracks: Vec<lmt::Out>, snds: Vec<(crate::sound::Clip, u32)>, dance: String, face: Option<String>, what: String, held: f64, part: Option<(u32, u32)>, still: bool }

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

#[derive(Default)]
struct Saved { names: BTreeMap<usize, String>, names_v: u32, made: Vec<(u32, String)>, base: Option<String>, loop_on: bool, centre: Option<bool>, lift: Option<bool>, model: Option<String>, view: u8, face_map: [u32; 10], recent: Vec<String> }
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
        o.lift = v["lift"].as_bool();
        if let Some(a) = v["recent"].as_array() { o.recent = a.iter().filter_map(|x| x.as_str().map(String::from)).take(10).collect(); }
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
            "base": self.base, "loop": self.loop_on, "centre": self.centre, "lift": self.lift, "model": self.model, "view": self.view, "views_v": 2, "face_map": self.face_map.to_vec(), "recent": self.recent})).unwrap()
    }
}

/// a sound in the gesture: the whole audio (shared with the undo steps) and its loudness envelope, where it starts (game frame),
/// the part used (from `cut0` seconds into the audio, `len` seconds long), volume (1 = as it is), fades (seconds), muted
#[derive(Clone)]
struct Snd { clip: std::rc::Rc<crate::sound::Clip>, peaks: std::rc::Rc<Vec<u8>>, at: u32, vol: f32, cut0: f64, len: f64, fi: f64, fo: f64, mute: bool }
impl Snd {
    fn new(c: crate::sound::Clip, at: u32) -> Snd { let p = c.peaks(); let len = c.secs(); Snd { clip: std::rc::Rc::new(c), peaks: std::rc::Rc::new(p), at, vol: 1.0, cut0: 0.0, len, fi: 0.0, fo: 0.0, mute: false } }
    fn end(&self) -> f64 { self.at as f64 + self.len * 60.0 }
    /// trim: play only from `a` to `b` (frames on the timeline); the cut parts can be pulled back later
    fn trim(&self, a: f64, b: f64) -> Snd {
        let lo = self.at as f64 - self.cut0 * 60.0;
        let hi = lo + self.clip.secs() * 60.0;
        let a = a.clamp(lo.max(1.0), (hi - 2.0).max(lo)).round();
        let b = b.clamp(a + 2.0, hi.max(a + 2.0));
        let mut s = self.clone();
        s.cut0 = (a - lo) / 60.0; s.len = (b - a) / 60.0; s.at = a as u32;
        s.fi = s.fi.min(s.len); s.fo = s.fo.min(s.len - s.fi);
        s
    }
    /// the audio as it plays: the used part with its fades (volume apart)
    fn used(&self) -> crate::sound::Clip { self.clip.cut_back(self.cut0 + self.len).cut_front(self.cut0).with_fades(self.fi, self.fo) }
    fn peak_at(&self, fr: f64) -> Option<u8> { if fr < self.at as f64 || fr > self.end() { return None; } self.peaks.get(((self.cut0 + (fr - self.at as f64) / 60.0) * 100.0) as usize).copied() }
    fn gain_at(&self, fr: f64) -> f32 {
        let t = (fr - self.at as f64) / 60.0;
        let mut g = 1.0f64;
        if self.fi > 0.0 && t < self.fi { g = t / self.fi; }
        if self.fo > 0.0 && t > self.len - self.fo { g = g.min((self.len - t) / self.fo); }
        g.clamp(0.0, 1.0) as f32
    }
}
/// what is being dragged on the timeline
#[derive(Clone, Copy)]
enum Drag { Sec(usize), Snd(usize, f64), SndL(usize), SndR(usize), FadeIn(usize), FadeOut(usize), Face(usize), Mark(bool) }
/// what undo brings back: faces, sounds, the marked part
struct Snap { faces: Option<Vec<(u32, u32)>>, face_edited: bool, sounds: Vec<Snd>, mark: Option<(u32, u32)>, markers: Vec<u32> }
/// saving a preview video: the frames to grab, where the pictures go
struct Export { frames: Vec<f64>, i: usize, dir: PathBuf, out: PathBuf, from: f64, to: f64, asked: bool, shown: u8 }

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
    orig_parts: Vec<(String, u32, u32)>,
    ot: f64,
    body: Option<crate::model::Model>,
    npc: Option<(u8, crate::model::Model)>,
    facelib: crate::faces::FaceLib,
    face_edited: bool,
    face_hover: Option<u32>,
    closeup: bool,
    /// sounds to play in the gesture: (audio, start game frame)
    sounds: Vec<Snd>,
    /// the sound picked on the timeline (volume / nudge / Delete act on it)
    snd_sel: Option<usize>,
    /// timeline: zoom (1 = the whole dance) and its first frame shown
    tl_zoom: f64,
    tl_v0: f64,
    /// playback speed (sounds only at 1x)
    speed: f64,
    /// marked part (game frames): playback loops there, the zip and video can use only it
    mark: Option<(u32, u32)>,
    zip_marked: bool,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    follow: bool,
    ghosts: bool,
    /// the dance mirrored (left and right swapped), made when first needed
    mirror: bool,
    mvmd: Option<vmd::Vmd>,
    /// ankle height in the rest pose (for the feet-under-the-floor check)
    feet_rest: f64,
    lift: bool,
    export: Option<Export>,
    /// video encoding running in the background
    enc: Option<std::thread::JoinHandle<Result<String, String>>>,
    view_rect: Rect,
    /// the next zip adds to the last one made (several dances in one zip)
    batch: bool,
    queue: Vec<std::rc::Rc<Job>>,
    split_on: bool,
    play_once: bool,
    sec: Vec<u32>,
    sec_key: (usize, usize, u32, u32, u32),
    cli_list: Vec<usize>,
    cli_fl: bool,
    /// sounds playing in the app: (output, dance frame it started at, wall clock start, last frame shown, sounds signature)
    audio: Option<(crate::sound::Out, f64, std::time::Instant, f64, u64)>,
    /// what is being dragged on the timeline
    drag: Option<Drag>,
    /// sounds that go on past the dance: the hunter holds the last pose until they end (the gesture gets longer)
    hold_end: bool,
    tl_last_t: f64,
    /// timeline: loop playback, snapping, time in MMD frames, markers (game frames)
    repeat: bool,
    snap_on: bool,
    tc_frames: bool,
    markers: Vec<u32>,
    /// right-click on the timeline: where (frame) and on which sound
    ctx_t: f64,
    ctx_snd: Option<usize>,
    face_filter: String,
    /// how much the body moves per MMD frame (0-255), for your dance [0] and the game's original [1], by pose list address
    mcache: [(usize, Vec<u8>); 2],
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
        let lift0 = saved.lift.unwrap_or(true);
        let mut app = App {
            root, vmd: None, face: None, model: None, mmd, hunter, base: None, base_lmt: van.iter().map(|l| lmt::Lmt::read(l.data.clone()).unwrap()).collect(), van, lists,
            kind: 1, still: false, slot: 260, conv: None, dirty: false, playing: true, t: 0.0, yaw: 0.35, pitch: 0.12, mod_name: String::new(),
            loop_on: saved.loop_on, centre: saved.centre.unwrap_or(true), saved, status: (String::new(), false), last_zip: None,
            shot: shot.map(|p| (p, 0, false)), shot_zip, renaming: None, scroll_to_slot: 6, show_orig: false, orig: None, orig_parts: vec![], ot: 0.0, body: None, npc: None, facelib: crate::faces::FaceLib::new(), face_edited: false, face_hover: None, closeup: false, sounds: vec![], audio: None, audio_off: false, chars: None, drag: None, hold_end: true, tl_last_t: -1.0, repeat: true, snap_on: true, tc_frames: false, markers: vec![], ctx_t: 0.0, ctx_snd: None, face_filter: String::new(), mcache: [(0, vec![]), (0, vec![])], zoom: 1.0, pan: egui::Vec2::ZERO, rules_open: false,
            snd_sel: None, tl_zoom: 1.0, tl_v0: 0.0, speed: 1.0, mark: None, zip_marked: true, undo: vec![], redo: vec![], follow: false, ghosts: false, mirror: false, mvmd: None, feet_rest: 0.0, lift: lift0, export: None, enc: None, view_rect: Rect::NOTHING, batch: false, queue: vec![], cli_list: vec![], cli_fl: false, split_on: true, play_once: false, sec: vec![], sec_key: (9, 0, 0, 0, 0),
        };
        // ankle height when standing straight: the floor line for the feet check
        if let Some(i) = app.hunter.index_of(17) { app.feet_rest = app.hunter.pose_local(&[], [0.0, crate::retarget::HUNTER_HIP_CM, 0.0]).wp[i][1]; }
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
        self.saved.loop_on = self.loop_on; self.saved.centre = Some(self.centre); self.saved.lift = Some(self.lift);
        self.saved.base = self.base.as_ref().map(|p| p.to_string_lossy().to_string());
        let d = self.root.join("work");
        if let Err(e) = std::fs::create_dir_all(&d).and_then(|_| std::fs::write(d.join("settings.json"), self.saved.to_json())) {
            self.status = (format!("Settings not saved ({}): {}", d.display(), e), true);
        }
    }

    /// many dances at once: each goes into the next free row and into the list, ready for one zip
    fn open_batch(&mut self, paths: Vec<PathBuf>) -> bool {
        // a folder of dances (not a character mod): its .vmd / .vpd files, also one folder down
        let mut files: Vec<PathBuf> = vec![];
        for p in &paths {
            if p.is_dir() {
                let mut found = vec![]; let mut model = false;
                let mut dirs = vec![(p.clone(), 0)];
                while let Some((d, depth)) = dirs.pop() {
                    for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                        let q = e.path();
                        if q.is_dir() { if depth < 1 { dirs.push((q, depth + 1)); } continue; }
                        let x = q.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                        if x == "mod3" { model = true; }
                        if x == "vmd" || x == "vpd" { found.push(q); }
                    }
                }
                if model || found.is_empty() { return false; }
                found.sort(); files.extend(found);
            } else { files.push(p.clone()); }
        }
        // sort: dances (body motion, poses, dance zips) and face-only files
        let mut dances: Vec<PathBuf> = vec![]; let mut faces: Vec<PathBuf> = vec![]; let mut rest: Vec<PathBuf> = vec![];
        for p in files {
            let x = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            match x.as_str() {
                "vpd" => dances.push(p),
                "zip" if is_dance_zip(&p) => dances.push(p),
                "vmd" => match std::fs::read(&p).ok().and_then(|d| vmd::read(&d).ok()) {
                    Some(v) if has_body(&v) => dances.push(p),
                    Some(v) if !v.morphs.is_empty() => faces.push(p),
                    _ => rest.push(p),
                },
                _ => rest.push(p),
            }
        }
        if dances.len() < 2 { return false; }
        let split_was = self.split_on; self.split_on = false;
        if !rest.is_empty() { self.open_files(rest); }
        let stem = |p: &Path| p.file_stem().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        let (mut done, mut failed, mut no_row) = (vec![], vec![], 0);
        for d in &dances {
            // its face file: same folder, the name starts the same (or the only dance and face there)
            let ds = stem(d);
            let same: Vec<&PathBuf> = faces.iter().filter(|f| f.parent() == d.parent()).collect();
            let alone = same.len() == 1 && dances.iter().filter(|x| x.parent() == d.parent()).count() == 1;
            let face = same.iter().map(|f| (f, stem(f).chars().zip(ds.chars()).take_while(|(a, b)| a == b).count())).filter(|(_, n)| *n >= 4.min(ds.chars().count()) || alone).max_by_key(|(_, n)| *n).map(|(f, _)| (*f).clone());
            if !d.extension().map(|e| e.eq_ignore_ascii_case("vpd")).unwrap_or(false) { self.still = KINDS[self.kind].still; }
            self.open_files(vec![d.clone()]);
            if self.status.1 || self.conv.is_none() { failed.push(d.file_name().unwrap_or_default().to_string_lossy().to_string()); continue; }
            if let Some(f) = face { self.open_files(vec![f]); }
            // the next free row: not changed by the pack, not in the list; gestures in parts take the loop part
            let list = self.lists[self.kind].clone();
            let cands: Vec<usize> = group_parts(&list, |s| self.slot_name(s)).into_iter().map(|g| match g.1 {
                Some((_, parts)) => parts.iter().find(|x| x.0.to_lowercase().contains("loop")).unwrap_or(&parts[0]).1,
                None => g.0 .1,
            }).collect();
            let at = cands.iter().position(|&s| s >= self.slot).unwrap_or(0);
            let file = self.file();
            let Some(row) = cands[at..].iter().chain(cands[..at].iter()).copied().find(|&s| !self.changed(s) && !self.queue.iter().any(|j| j.file == file && j.slot == s)) else { no_row += 1; continue; };
            self.slot = row; self.loop_on = self.default_loop(); self.scroll_to_slot = 6; self.ot = 0.0;
            self.queue_add();
            if self.status.1 { failed.push(d.file_name().unwrap_or_default().to_string_lossy().to_string()); } else { done.push(stem(d)); }
        }
        if !done.is_empty() && !self.batch { self.mod_name = format!("Dances - {}", done.join(", ").chars().take(60).collect::<String>()); }
        let mut msg = format!("{} dance{} put in free rows and in the list. Check them, then press Make mod zip ({}) to make one zip with all of them.", done.len(), if done.len() == 1 { "" } else { "s" }, self.queue.len());
        if !failed.is_empty() { msg += &format!(" Could not use: {}.", failed.join(", ")); }
        if no_row > 0 { msg += &format!(" {} had no free row left.", no_row); }
        self.status = (msg, done.is_empty());
        self.split_on = split_was;
        true
    }

    fn open_files(&mut self, paths: Vec<PathBuf>) {
        if (paths.len() > 1 || paths.first().map(|p| p.is_dir()).unwrap_or(false)) && self.open_batch(paths.clone()) { return; }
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
                        self.new_dance(format!("Pose - {}", stem));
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
                            self.new_dance(format!("Dance - {}", stem));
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
                    "wav" | "mp3" | "ogg" | "flac" | "m4a" | "aac" | "opus" | "wma" => { let at = (self.t.round() as u32).max(1); self.add_sound(&p, at) }
                    "zip" | "lmt" => { self.set_base(Some(p.clone())); Ok("Gesture file to add to changed.".into()) }
                    _ => Err("drop a .vmd dance or .vpd pose, or the zip they came in (or a .pmx model, or a dance-pack .zip)".into()),
                }
            })).unwrap_or_else(|_| Err("this file looks damaged and could not be read".into()));
            if res.is_ok() && self.vmd.as_ref().map(|v| v.0 == p || v.0.starts_with(&p)).unwrap_or(false) { self.add_recent(&p); }
            match res { Ok(s) => self.status = (s, false), Err(e) => self.status = (format!("{}: {}", p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(), e), true) }
        }
        self.reconvert();
    }

    /// a downloaded MMD dance zip: the dance with the most body keys, its face-only .vmd if there is one, else a .vpd pose
    fn open_dance_zip(&mut self, p: &Path, d: &[u8]) -> Result<String, String> {
        let mut bodies: Vec<(String, vmd::Vmd, usize)> = vec![];
        let mut faces: Vec<(String, vmd::Vmd, usize)> = vec![];
        let mut poses: Vec<(String, vmd::Vmd)> = vec![];
        let mut song: Option<(String, Vec<u8>)> = None;
        for (n, data) in crate::zipw::read_zip(d)? {
            let l = n.to_lowercase();
            if [".wav", ".mp3", ".ogg", ".flac", ".m4a", ".aac", ".opus", ".wma"].iter().any(|e| l.ends_with(e)) {
                if song.as_ref().map(|x| data.len() > x.1.len()).unwrap_or(true) { song = Some((n.rsplit('/').next().unwrap_or(&n).to_string(), data)); }
                continue;
            }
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
            self.new_dance(format!("Dance - {}", vp.file_stem().unwrap_or_default().to_string_lossy()));
            self.vmd = Some((vp, v)); self.face = None; self.dirty = true; self.t = 0.0; self.playing = true; self.show_orig = false; self.face_edited = false;
            let mut msg = format!("Loaded {} from {}.", name, zip_name);
            if let Some((fname, fv, _)) = faces.into_iter().next() { msg += &format!(" Face keys from {}.", fname); self.face = Some((p.join(fname), fv)); }
            if !bodies.is_empty() { msg += &format!(" The zip has {} other dance{} ({}); unzip it and drop the one you want.", bodies.len(), if bodies.len() > 1 { "s" } else { "" }, bodies.iter().map(|b| b.0.as_str()).collect::<Vec<_>>().join(", ")); }
            msg += &self.drop_sounds();
            // the song that came with the dance starts with it
            if let Some((sn, sd)) = song {
                let ext = sn.rsplit('.').next().unwrap_or("wav").to_lowercase();
                let tmp = self.root.join("work").join(format!("song_from_zip.{}", ext));
                let r = std::fs::create_dir_all(self.root.join("work")).and_then(|_| std::fs::write(&tmp, &sd)).map_err(|e| e.to_string()).and_then(|_| crate::sound::load(&tmp));
                let _ = std::fs::remove_file(&tmp);
                match r {
                    Ok(mut cl) => { cl.name = sn.rsplit_once('.').map(|x| x.0.to_string()).unwrap_or(sn.clone()); self.sounds.push(Snd::new(cl, 1)); msg += &format!(" Its song {} is added as a sound.", sn); }
                    Err(e) => msg += &format!(" Its song {} could not be read ({}).", sn, e),
                }
            }
            return Ok(msg);
        }
        if let Some((name, v)) = poses.into_iter().next() {
            let vp = p.join(&name);
            self.new_dance(format!("Pose - {}", vp.file_stem().unwrap_or_default().to_string_lossy()));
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

    /// a new dance: its zip name (kept while adding to a zip), no marked part, nothing to undo
    fn new_dance(&mut self, name: String) {
        if !self.batch { self.mod_name = name; }
        self.mark = None; self.markers.clear(); self.undo.clear(); self.redo.clear(); self.snd_sel = None; self.tl_zoom = 1.0; self.tl_v0 = 0.0; self.mvmd = None;
    }
    /// the dance as converted: mirrored when asked
    fn dance(&self) -> Option<&vmd::Vmd> { if self.mirror { self.mvmd.as_ref() } else { self.vmd.as_ref().map(|x| &x.1) } }
    fn add_recent(&mut self, p: &Path) {
        let s = p.to_string_lossy().to_string();
        self.saved.recent.retain(|x| x != &s); self.saved.recent.insert(0, s); self.saved.recent.truncate(10); self.save();
    }
    fn add_sound(&mut self, p: &Path, at: u32) -> Result<String, String> {
        if self.sounds.len() >= crate::sound::MAX_SOUNDS { return Err(format!("a gesture can have up to {} sounds", crate::sound::MAX_SOUNDS)); }
        let cl = crate::sound::load(p).map_err(|e| format!("Cannot use that sound: {}", e))?;
        self.push_undo();
        let msg = format!("Sound \"{}\" ({}) starts at {}.", cl.name, secs((cl.secs() * 60.0) as u32), secs_f(at as f64));
        self.sounds.push(Snd::new(cl, at)); self.snd_sel = Some(self.sounds.len() - 1);
        Ok(msg)
    }
    fn snap(&self) -> Snap { Snap { faces: self.conv.as_ref().map(|c| c.faces.clone()), face_edited: self.face_edited, sounds: self.sounds.clone(), mark: self.mark, markers: self.markers.clone() } }
    fn push_undo(&mut self) { let s = self.snap(); self.undo.push(s); if self.undo.len() > 100 { self.undo.remove(0); } self.redo.clear(); }
    fn restore(&mut self, s: Snap) {
        if let (Some(f), Some(c)) = (s.faces, &mut self.conv) { c.set_faces(f); }
        self.face_edited = s.face_edited; self.sounds = s.sounds; self.mark = s.mark; self.markers = s.markers; self.snd_sel = None; self.drag = None; self.audio = None;
    }
    fn undo(&mut self) { if let Some(s) = self.undo.pop() { let now = self.snap(); self.redo.push(now); self.restore(s); self.status = ("Undone.".into(), false); } }
    fn redo(&mut self) { if let Some(s) = self.redo.pop() { let now = self.snap(); self.undo.push(now); self.restore(s); self.status = ("Redone.".into(), false); } }
    /// the play head on by `d` game frames (2 = one MMD frame)
    fn step(&mut self, d: f64) {
        self.playing = false;
        if self.showing_orig() { let n = self.orig.as_ref().map(|x| x.2.frames as f64).unwrap_or(0.0); self.ot = (self.ot + d).round().clamp(0.0, n); }
        else { let n = self.conv.as_ref().map(|x| x.frames as f64).unwrap_or(0.0); self.t = (self.t + d).round().clamp(0.0, n); }
    }
    fn set_mark(&mut self, start: bool, t: f64) {
        if self.conv.is_none() { return; }
        let n = self.full_end() as u32;
        let f = (((t / 2.0).round() * 2.0) as u32).min(n);
        self.push_undo();
        let (a, b) = self.mark.unwrap_or((0, n));
        let m = if start { (f.min(n.saturating_sub(2)), b.max(f + 2).min(n)) } else { (a.min(f.saturating_sub(2)), f.max(2)) };
        self.mark = Some(m);
    }
    /// where your dance plays: the marked part, else all of it
    /// where the dance ends with its held last pose (the latest sound end, when Hold end is on)
    fn full_end(&self) -> f64 {
        let n = self.conv.as_ref().map(|c| c.frames as f64).unwrap_or(0.0);
        if !self.hold_end || self.still { return n; }
        self.sounds.iter().filter(|s| !s.mute).map(|s| s.end().ceil() + 2.0).fold(n, f64::max)
    }
    fn play_range(&self) -> (f64, f64) {
        let n = self.full_end();
        match self.mark { Some((a, b)) => (a as f64, (b as f64).min(n)), None => (0.0, n) }
    }
    /// grab the preview picture by picture (30 a second), then ffmpeg makes the .mp4
    fn start_export(&mut self) {
        if self.conv.is_none() { return; }
        let (lo, hi) = self.play_range();
        let dir = self.root.join("work").join("video_frames");
        let _ = std::fs::remove_dir_all(&dir);
        if let Err(e) = std::fs::create_dir_all(&dir) { self.status = (format!("Cannot save the video: {}", e), true); return; }
        let out = self.root.join("out").join(format!("{}.mp4", clean_name(&self.mod_name)));
        let frames: Vec<f64> = (0..).map(|i| lo + i as f64 * 2.0).take_while(|f| *f <= hi).collect();
        self.show_orig = false; self.playing = false;
        self.export = Some(Export { frames, i: 0, dir, out, from: lo, to: hi, asked: false, shown: 0 });
    }

    /// sounds belong to the dance they were placed on: a new dance starts without them
    fn drop_sounds(&mut self) -> String {
        if self.sounds.is_empty() { return String::new(); }
        let n = self.sounds.len();
        self.sounds.clear(); self.audio = None; self.drag = None; self.snd_sel = None;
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
        if self.mirror && self.mvmd.is_none() { self.mvmd = self.vmd.as_ref().map(|x| mirror_vmd(&x.1)); }
        if let Some(v) = self.dance() {
            let mut c = convert::convert_lift(v, &self.mmd, &self.hunter, 0, v.last_frame, self.centre, self.face.as_ref().map(|x| &x.1), &self.saved.face_map, if self.lift { Some(self.feet_rest) } else { None });
            if let (Some(ia), Some(ib)) = (self.hunter.index_of(17), self.hunter.index_of(21)) {
                let low: Vec<f64> = c.poses.iter().map(|p| p.wp[ia][1].min(p.wp[ib][1]) - self.feet_rest).collect();
                let n = low.iter().filter(|x| **x < -3.0).count();
                if n * 100 >= low.len().max(1) { c.notes.push(format!("feet go under the floor in {}% of the dance (down to {:.0} cm)", n * 100 / low.len().max(1), -low.iter().cloned().fold(0.0, f64::min))); }
            }
            if self.mirror { c.notes.push("mirrored: left and right swapped".into()); }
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
    /// the stretch of the dance whose last pose matches its first best (and moves the same way): a seamless loop.
    /// Gesture in parts: moves the loop part's dividers; else sets the trim.
    fn find_loop(&mut self) {
        let Some(c) = &self.conv else { return };
        let n = c.poses.len();
        if n < 40 { self.status = ("The dance is too short to look for a loop.".into(), true); return; }
        let feat: Vec<Vec<f32>> = c.poses.iter().map(|p| p.wp.iter().flat_map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]).collect()).collect();
        let joints = (feat[0].len() / 3).max(1) as f32;
        let d = |i: usize, j: usize| -> f32 { feat[i].iter().zip(&feat[j]).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() };
        // pose and motion: here and a little later
        let cost = |i: usize, j: usize| -> f32 { (d(i, j) / joints).sqrt() + 0.5 * (d((i + 3).min(n - 1), (j + 3).min(n - 1)) / joints).sqrt() };
        // where the loop may start and end (pose index = frame / 2)
        let split = self.split_parts();
        let (mut a_rng, mut b_rng) = ((0, n / 2), (n / 2, n - 1));
        let mut li = 0;
        if let Some(parts) = &split {
            let bd = self.sec_bounds();
            li = parts.iter().position(|p| p.0.to_lowercase().contains("loop")).or_else(|| parts.iter().position(|p| Self::entry_info(&self.van[self.file()], p.1).map(|x| x.1 >= 0).unwrap_or(false))).unwrap_or(parts.len() / 2);
            let (lo, hi) = ((bd[li] / 2) as usize, ((bd[li + 1] / 2) as usize).min(n - 1));
            let last = ((bd[bd.len() - 1] / 2) as usize).min(n - 1);
            a_rng = if li > 0 { ((bd[li - 1] / 2) as usize + 1, (lo + hi) / 2) } else { (lo, lo) };
            b_rng = if li + 1 < parts.len() { ((lo + hi) / 2, ((bd[li + 2] / 2) as usize).saturating_sub(1).min(n - 2)) } else { (last, last) };
            if a_rng.1 < a_rng.0 { a_rng.1 = a_rng.0; }
            if b_rng.1 < b_rng.0 { b_rng.1 = b_rng.0; }
        }
        let span = (b_rng.1.saturating_sub(a_rng.0)).max(1);
        let min_len = (span / 4).max(15);
        let pen = 3.0f32; // cm: a loop as long as the dance is worth this much mismatch
        let best = |step: usize, ar: (usize, usize), br: (usize, usize)| -> Option<(f32, usize, usize)> {
            let mut out: Option<(f32, usize, usize)> = None;
            let mut a = ar.0;
            while a <= ar.1 {
                let mut b = br.0.max(a + min_len);
                while b <= br.1 {
                    let s = cost(a, b) + pen * (1.0 - (b - a) as f32 / span as f32);
                    if out.map(|o| s < o.0).unwrap_or(true) { out = Some((s, a, b)); }
                    b += step;
                }
                a += step;
            }
            out
        };
        let step = ((a_rng.1 - a_rng.0 + 1) * (b_rng.1 - b_rng.0 + 1) / 1_500_000).max(1).min(12);
        let step = (step as f32).sqrt().ceil() as usize;
        let Some((_, a, b)) = best(step, a_rng, b_rng) else { self.status = ("No loop found: the dance is too short for one.".into(), true); return; };
        let fine = |x: usize, r: (usize, usize)| (x.saturating_sub(step).max(r.0), (x + step).min(r.1));
        let (_, a, b) = best(1, fine(a, a_rng), fine(b, b_rng)).unwrap_or((0.0, a, b));
        let miss = (d(a, b) / joints).sqrt();
        let (fa, fb) = (2 * a as u32, 2 * b as u32);
        self.push_undo();
        if split.is_some() {
            if li > 0 { self.sec[li - 1] = fa; }
            if li < self.sec.len() { self.sec[li] = fb; }
        } else { self.mark = Some((fa, fb)); self.zip_marked = true; }
        self.t = fa as f64; self.playing = true;
        self.status = (format!("Loop found: {} - {} ({}), the poses there differ by about {:.1} cm{}.", self.tfmt(fa as f64), self.tfmt(fb as f64), secs_f((fb - fa) as f64), miss,
            if split.is_some() { ": the loop part's dividers are moved there" } else { ": the dance is trimmed to it (Loop on makes it repeat)" }), false);
        if split.is_none() { self.loop_on = true; }
    }

    /// the parts (start / loop / end ...) of the gesture the row belongs to
    fn group_of(&self, slot: usize) -> Option<Vec<(String, usize)>> {
        group_parts(&self.lists[self.kind], |s| self.slot_name(s)).into_iter().find_map(|g| g.1.filter(|x| x.1.iter().any(|p| p.1 == slot)).map(|x| x.1))
    }
    /// the dance goes over all parts of the picked gesture, one piece each
    fn split_parts(&self) -> Option<Vec<(String, usize)>> {
        if !self.split_on || self.still || self.conv.is_none() { return None; }
        self.group_of(self.slot)
    }
    /// where each piece starts and ends: 0, the dividers, the dance's end
    fn sec_bounds(&self) -> Vec<u32> {
        let (a, e) = self.split_range();
        let mut b = vec![a]; b.extend(self.sec.iter().copied()); b.push(e); b
    }
    /// the part of the dance that is split: the trimmed part when the zip is trimmed, else all of it
    fn split_range(&self) -> (u32, u32) {
        let n = self.conv.as_ref().map(|c| c.frames).unwrap_or(0);
        match self.mark { Some((a, b)) if self.zip_marked => { let a = a.min(n.saturating_sub(2)); (a, b.min(n).max(a + 2)) } _ => (0, n) }
    }
    /// new gesture or new dance: parts that play once get the game's own length, the looping part the rest
    fn ensure_sec(&mut self) {
        let Some(parts) = self.split_parts() else { return };
        let n0 = self.conv.as_ref().map(|c| c.frames).unwrap_or(0);
        let (a0, e0) = self.split_range();
        let key = (self.kind, parts[0].1, n0, a0, e0);
        if self.sec_key == key && self.sec.len() + 1 == parts.len() { return; }
        // only the trim changed: keep the dividers, inside the trimmed part
        if (self.sec_key.0, self.sec_key.1, self.sec_key.2) == (key.0, key.1, key.2) && self.sec.len() + 1 == parts.len() && e0 >= a0 + 2 * parts.len() as u32 {
            self.sec_key = key;
            let k = self.sec.len() as u32;
            for i in 0..self.sec.len() { self.sec[i] = self.sec[i].clamp(a0 + 2 * (i as u32 + 1), e0 - 2 * (k - i as u32)); }
            for i in 1..self.sec.len() { if self.sec[i] < self.sec[i - 1] + 2 { self.sec[i] = self.sec[i - 1] + 2; } }
            return;
        }
        self.sec_key = key;
        let n = e0 - a0;
        let van = &self.van[self.file()];
        let info: Vec<(u32, bool)> = parts.iter().map(|p| { let e = Self::entry_info(van, p.1).unwrap_or((60, -1)); (e.0, e.1 >= 0 || p.0.to_lowercase().contains("loop")) }).collect();
        let cap = (n / (2 * parts.len() as u32)).max(2);
        let fixed: u32 = info.iter().filter(|x| !x.1).map(|x| x.0.clamp(2, cap)).sum();
        let loops = info.iter().filter(|x| x.1).count().max(1) as u32;
        let share = n.saturating_sub(fixed) / loops;
        let mut at = 0; self.sec.clear();
        for (i, x) in info.iter().enumerate() {
            if i + 1 == info.len() { break; }
            at += if x.1 { share } else { x.0.clamp(2, cap) };
            self.sec.push(a0 + (at / 2 * 2).clamp(2, n.saturating_sub(2)));
        }
        for i in 1..self.sec.len() { if self.sec[i] < self.sec[i - 1] + 2 { self.sec[i] = self.sec[i - 1] + 2; } }
    }
    fn slot_now(&self, s: usize) -> (String, Color32) {
        if let Some(j) = self.queue.iter().find(|j| j.file == self.file() && j.slot == s) { return (format!("in list: {} ({})", if j.still { "still pose".to_string() } else { j.dance.clone() }, secs(j.frames)), GREEN); }
        let (fr, lp) = Self::entry_info(&self.base_lmt[self.file()], s).unwrap_or((0, 0));
        if !self.changed(s) { return (format!("original ({}{})", secs(fr), if lp >= 0 { ", loops" } else { "" }), SUB); }
        let name = self.saved.made.iter().rev().find(|x| x.0 == fr).map(|x| x.1.clone()).or_else(|| KNOWN.iter().find(|x| x.0 == fr).map(|x| x.1.to_string()));
        match name { Some(n) => (format!("now: {} ({})", n, secs(fr)), SKY_DEEP), None => (format!("changed by a mod ({})", secs(fr)), SKY_DEEP) }
    }

    /// the gesture as it goes into the zip, from what is on screen now (row, dance, part, sounds)
    fn make_job(&self) -> Result<Vec<Job>, String> {
        // a gesture in parts: one piece of the dance into each part
        if let Some(parts) = self.split_parts() {
            if self.play_once { return self.once_jobs(&parts); }
            let b = self.sec_bounds();
            return parts.iter().enumerate().map(|(i, p)| {
                let lp = Self::entry_info(&self.van[self.file()], p.1).map(|x| x.1 >= 0).unwrap_or(false);
                self.job_at(p.1, Some((b[i], b[i + 1])), lp, true)
            }).collect();
        }
        Ok(vec![self.job_at(self.slot, if self.zip_marked && !self.still { self.mark } else { None }, self.loop_on, false)?])
    }
    /// play once: the whole dance in the first part, the other parts only hold its last pose (the loop part loops that still)
    fn once_jobs(&self, parts: &[(String, usize)]) -> Result<Vec<Job>, String> {
        let Some(c0) = &self.conv else { return Err("Open a dance (.vmd) or pose (.vpd) first.".into()); };
        let (a, e) = self.split_range();
        let whole = a == 0 && e >= c0.frames;
        let mut out = vec![self.job_at(parts[0].1, if whole { None } else { Some((a, e)) }, false, false)?];
        let last = &c0.poses[((e / 2) as usize).min(c0.poses.len() - 1)];
        for p in &parts[1..] {
            let lp = Self::entry_info(&self.van[self.file()], p.1).map(|x| x.1 >= 0).unwrap_or(false);
            let h = convert::still(&self.hunter, last, if lp { 60 } else { 20 });
            out.push(Job { file: self.file(), kind: self.kind, slot: p.1, frames: h.frames, loop_frame: if lp { 0 } else { -1 }, tracks: h.tracks, snds: vec![],
                dance: format!("{} (last pose held)", out[0].dance), face: None, what: self.slot_name(p.1), held: 0.0, part: None, still: false });
        }
        Ok(out)
    }
    fn job_at(&self, slot: usize, marked: Option<(u32, u32)>, loop_on: bool, section: bool) -> Result<Job, String> {
        let Some(c0) = &self.conv else { return Err("Open a dance (.vmd) or pose (.vpd) first.".into()); };
        let dn = c0.frames;
        // a trim that reaches past the dance holds the last pose
        let marked = marked.map(|(a, b)| (a.min(dn.saturating_sub(2)), b));
        let mut own: Option<Conv> = None;
        if self.still { own = Some(convert::still(&self.hunter, &c0.poses[((self.t / 2.0).floor() as usize).min(c0.poses.len() - 1)], 60)); }
        else if let (Some((a, b)), Some(v)) = (marked, self.dance()) {
            let b2 = b.min(dn).max(a + 2);
            let mut t = convert::convert_lift(v, &self.mmd, &self.hunter, a / 2, b2 / 2, self.centre, self.face.as_ref().map(|x| &x.1), &self.saved.face_map, if self.lift { Some(self.feet_rest) } else { None });
            t.set_faces(shift_faces(&c0.faces, a, b2));
            if b > b2 { t = convert::hold_end(&self.hunter, &t, b - a); }
            own = Some(t);
        }
        // sounds as they sit in the gesture: moved with the marked part, cut where it starts, at their volume
        let a0 = marked.map(|m| m.0).unwrap_or(0) as i64;
        let snds: Vec<(crate::sound::Clip, u32)> = self.sounds.iter().filter(|s| !s.mute).filter_map(|s| {
            let rel = s.at as i64 - a0;
            let cl = s.used().with_volume(s.vol);
            let (cl, at) = if rel >= 1 { (cl, rel as u32) } else { (cl.cut_front((1 - rel) as f64 / 60.0), 1) };
            // a part of a gesture in parts: the sound stops where the part ends (the next part goes on with it)
            let cl = match (section, marked) { (true, Some((a, b))) => cl.cut_back((b.saturating_sub(a) as f64 - at as f64) / 60.0), _ => cl };
            if cl.pcm.is_empty() { None } else { Some((cl, at)) }
        }).take(crate::sound::MAX_SOUNDS).collect();
        // sounds that go on past the dance: hold the last pose until they end (Hold end), else they stop with the dance
        let need = snds.iter().map(|s| s.1 + (s.0.secs() * 60.0).ceil() as u32 + 2).max().unwrap_or(0);
        let cur = own.as_ref().unwrap_or(c0);
        if self.hold_end && !self.still && marked.is_none() && need > cur.frames { own = Some(convert::hold_end(&self.hunter, cur, need)); }
        let (frames, tracks) = match own { Some(c) => (c.frames, c.tracks), None => (c0.frames, c0.tracks.clone()) };
        let held = if !self.still && marked.is_none() && frames > dn { (frames - dn) as f64 / 60.0 } else { 0.0 };
        let snds: Vec<(crate::sound::Clip, u32)> = snds.into_iter().filter(|x| x.1 < frames).collect();
        let n = self.lists[self.kind].iter().position(|&x| x == slot).map(|i| i + 1).unwrap_or(0);
        let nm = self.slot_name(slot);
        Ok(Job {
            file: self.file(), kind: self.kind, slot, frames, loop_frame: if loop_on || self.still { 0 } else { -1 }, tracks, snds,
            dance: self.vmd.as_ref().map(|x| x.0.file_stem().unwrap().to_string_lossy().to_string()).unwrap_or_default(),
            face: self.face.as_ref().map(|x| x.0.file_stem().unwrap_or_default().to_string_lossy().to_string()),
            what: if !nm.is_empty() { nm } else { format!("{} #{}", KINDS[self.kind].word.to_lowercase(), n) },
            held, part: if section { None } else { marked }, still: self.still,
        })
    }

    /// keep the gesture on screen in the list (one per row: a row already in the list is replaced)
    fn queue_add(&mut self) {
        self.ensure_sec();
        match self.make_job() {
            Ok(js) => {
                let what = js.iter().map(|j| j.what.clone()).collect::<Vec<_>>().join(", ");
                let mut msg = "added to";
                for j in js { if let Some(i) = self.queue.iter().position(|x| x.file == j.file && x.slot == j.slot) { self.queue[i] = std::rc::Rc::new(j); msg = "replaced in"; } else { self.queue.push(std::rc::Rc::new(j)); } }
                self.status = (format!("\"{}\" {} the list ({} gesture{}). Pick another row (and dance) for the next one, then press Make mod zip.", what, msg, self.queue.len(), if self.queue.len() == 1 { "" } else { "s" }), false);
            }
            Err(e) => self.status = (e, true),
        }
    }

    fn make_zip(&mut self) {
        self.ensure_sec();
        let jobs: Vec<std::rc::Rc<Job>> = if !self.queue.is_empty() { self.queue.clone() } else {
            match self.make_job() { Ok(js) => js.into_iter().map(std::rc::Rc::new).collect(), Err(e) => { self.status = (e, true); return; } }
        };
        let name = clean_name(&self.mod_name);
        match self.write_jobs(&jobs, &name) {
            Ok(zp) => {
                for j in &jobs { if !j.still { self.saved.made.push((j.frames, j.dance.clone())); } }
                let any_snd = jobs.iter().any(|j| !j.snds.is_empty());
                let one_file = jobs.iter().all(|j| j.file == jobs[0].file);
                let what = if jobs.len() == 1 { jobs[0].what.clone() } else { format!("{} gestures: {}", jobs.len(), jobs.iter().map(|j| j.what.as_str()).collect::<Vec<_>>().join(", ")) };
                let j0 = &jobs[0];
                let held_note = if jobs.len() == 1 && j0.held > 0.0 { format!(" The last pose is held {:.1} s so the sounds can finish.", j0.held) } else { String::new() };
                let part = if jobs.len() == 1 { j0.part.map(|(a, b)| format!(" Part {} - {}.", secs_f(a as f64), secs_f(b as f64))).unwrap_or_default() } else { String::new() };
                self.status = (format!("Made \"{}\" ({}). Install it with your mod manager (only one mod that changes {} can be on{}).", zp.file_name().unwrap().to_string_lossy(), what, if one_file { "this motion file" } else { "these motion files" }, if any_snd { ", and one that changes the player sound list" } else { "" }) + &held_note + &part, false);
                self.last_zip = Some(zp);
                self.save();
            }
            Err(e) => self.status = (format!("Could not make the zip: {}", e), true),
        }
    }

    /// one zip with every gesture of the list (each motion file once, every sound in one bank)
    fn write_jobs(&self, jobs: &[std::rc::Rc<Job>], name: &str) -> Result<PathBuf, String> {
        let mut lmts: Vec<Option<lmt::Lmt>> = (0..FILES.len()).map(|_| None).collect();
        for j in jobs {
            let base = match lmts[j.file].take() { Some(l) => l, None => lmt::Lmt::read(self.base_lmt[j.file].data.clone())? };
            let req0 = crate::sound::req_base(j.file, j.slot);
            let snd_at: Vec<(u16, u32, u32)> = j.snds.iter().enumerate().map(|(k, s)| (req0 + k as u16, s.1, s.1 + (s.0.secs() * 60.0).ceil() as u32 + 2)).collect();
            let data = lmt::add_entry(&base, j.slot, j.slot, j.frames, j.loop_frame, 2, &j.tracks, &snd_at)?;
            // read back: our entry decodes, every other entry unchanged
            let back = lmt::Lmt::read(data)?;
            for i in 0..base.offsets.len() { if i != j.slot && back.offsets[i] != base.offsets[i] { return Err("check failed: another entry moved".into()); } }
            let e = back.entry(j.slot)?.ok_or("check failed: new gesture missing")?;
            if e.frames != j.frames + 1 || e.tracks.len() != j.tracks.len() { return Err("check failed: new gesture differs".into()); }
            lmts[j.file] = Some(back);
        }
        let out = self.root.join("out"); std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        let zp = out.join(format!("{}.zip", name));
        // keep the other files of a dance-pack zip we add to
        let mut files: Vec<(String, Vec<u8>)> = vec![];
        let mut old: BTreeMap<String, Vec<u8>> = Default::default();
        let ours = |n: &str| { let n = n.to_lowercase(); FILES.iter().enumerate().any(|(i, k)| lmts[i].is_some() && n.ends_with(k.tail)) };
        if let Some(b) = &self.base { if b.extension().map(|x| x.eq_ignore_ascii_case("zip")).unwrap_or(false) {
            if let Ok(z) = std::fs::read(b) { for (n, d) in zipw::read_zip(&z)? { if !ours(&n) { old.insert(n.replace('\\', "/").to_lowercase(), d.clone()); files.push((n, d)); } } }
        } }
        for (i, l) in lmts.into_iter().enumerate() { if let Some(l) = l { files.push((FILES[i].path.to_string(), l.data)); } }
        // sounds: our bank + the player sound event list and bank list (the pack's other gestures' sounds are kept)
        let mut sf_last: Option<Vec<(String, Vec<u8>)>> = None;
        for j in jobs {
            let req0 = crate::sound::req_base(j.file, j.slot);
            let new: Vec<(u16, Vec<u8>)> = j.snds.iter().enumerate().map(|(k, s)| (req0 + k as u16, crate::sound::adpcm_wem(&s.0))).collect();
            if let Some(sf) = crate::sound::pack_files(&old, req0, &new)? {
                for (n, d) in &sf { old.insert(n.replace('\\', "/").to_lowercase(), d.clone()); }
                sf_last = Some(sf);
            }
        }
        if let Some(sf) = sf_last {
            let is_snd = |n: &str| { let n = n.replace('\\', "/").to_lowercase(); sf.iter().any(|x| x.0.to_lowercase() == n) };
            files.retain(|x| !is_snd(&x.0));
            files.extend(sf);
        }
        zipw::write_zip(&zp, &files)?;
        Ok(zp)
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
            if ui.button(egui::RichText::new("Open .vmd / .vpd ...").font(f(15.0))).clicked() { let p = open_dialog("MMD motion or pose (.vmd, .vpd, or the .zip they came in)\0*.vmd;*.vpd;*.zip\0MMD model (.pmx)\0*.pmx\0\0", "Pick the dance (.vmd) and, if it has one, its face file, a pose (.vpd), or the zip they came in (pick several dances to convert them all into one zip)"); self.open_files(p); }
            let recent: Vec<PathBuf> = self.saved.recent.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
            let mut pick: Option<PathBuf> = None;
            ui.add_enabled_ui(!recent.is_empty(), |ui| {
                ui.menu_button(egui::RichText::new("Recent").font(f(14.0)), |mu| {
                    for p in &recent { if mu.button(egui::RichText::new(p.file_name().unwrap_or_default().to_string_lossy()).font(f(14.0))).on_hover_text(p.display().to_string()).clicked() { pick = Some(p.clone()); mu.close_menu(); } }
                });
            });
            ui.label(egui::RichText::new("or drop it on the window").font(f(14.0)).color(SUB));
            if let Some(p) = pick { self.open_files(vec![p]); }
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
            if ui.selectable_label(self.base.is_none(), egui::RichText::new("the game's originals").font(f(14.0))).clicked() { self.set_base(None); self.batch = false; }
            if ui.selectable_label(self.base.is_some(), egui::RichText::new("my mod pack ...").font(f(14.0))).clicked() {
                if let Some(p) = open_dialog("Dance pack (.zip or .lmt)\0*.zip;*.lmt\0\0", "Pick the dance pack zip to add this dance to").into_iter().next() { self.set_base(Some(p)); }
            }
        });
        if let Some(b) = &self.base { ui.label(egui::RichText::new(format!("{} (its other dances stay)", b.file_name().unwrap().to_string_lossy())).font(f(13.0)).color(SKY_DEEP)); }
        egui::ScrollArea::vertical().max_height(ui.available_height() - 250.0 - if self.queue.is_empty() { 0.0 } else { 52.0 + 22.0 * self.queue.len().min(4) as f32 }).auto_shrink([false, false]).show(ui, |ui| {
            let list = self.lists[self.kind].clone();
            // gestures in parts ("X - start", "X - loop", "X - end") share one row with a button per part
            let groups = group_parts(&list, |s| self.slot_name(s));
            for g in groups {
            if let Some((title, parts)) = g.1 {
                let sel_any = parts.iter().any(|x| x.1 == self.slot);
                let cols = parts.len().min(3); let rows = (parts.len() + 2) / 3;
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0 + 44.0 * rows as f32), Sense::click());
                let p = ui.painter().clone();
                p.rect_filled(r.shrink2(vec2(0.0, 1.0)), Rounding::same(6.0), if sel_any { Color32::from_rgb(0xEE, 0xF8, 0xFE) } else if resp.hovered() { PANEL } else { Color32::WHITE });
                if sel_any { p.rect_stroke(r.shrink2(vec2(0.0, 1.0)), Rounding::same(6.0), Stroke::new(1.5f32, SKY)); }
                p.text(pos2(r.left() + 10.0, r.top() + 12.0), Align2::LEFT_CENTER, &title, fb(14.0), INK);
                p.text(pos2(r.right() - 10.0, r.top() + 12.0), Align2::RIGHT_CENTER, format!("entries {}-{}", parts[0].1, parts[parts.len() - 1].1), f(12.0), SUB);
                let w = (r.width() - 20.0 - 6.0 * (cols as f32 - 1.0)) / cols as f32;
                for (k, (part, s)) in parts.iter().enumerate() {
                    let s = *s;
                    let br = Rect::from_min_size(pos2(r.left() + 10.0 + (k % cols) as f32 * (w + 6.0), r.top() + 24.0 + (k / cols) as f32 * 44.0), vec2(w, 40.0));
                    let bresp = ui.interact(br, ui.id().with(("part", s)), Sense::click());
                    let sel = s == self.slot;
                    p.rect_filled(br, Rounding::same(5.0), if sel { Color32::from_rgb(0xDD, 0xF1, 0xFC) } else if bresp.hovered() { PANEL } else { Color32::from_rgb(0xF6, 0xF8, 0xFA) });
                    p.rect_stroke(br, Rounding::same(5.0), Stroke::new(if sel { 2.0f32 } else { 1.0 }, if sel { SKY } else { Color32::from_rgb(0xDD, 0xE3, 0xE9) }));
                    let (now, col) = self.slot_now(s);
                    p.text(pos2(br.left() + 8.0, br.top() + 11.0), Align2::LEFT_CENTER, part, fb(13.0), INK);
                    p.text(pos2(br.right() - 6.0, br.top() + 11.0), Align2::RIGHT_CENTER, format!("{}", s), f(11.0), SUB);
                    p.with_clip_rect(br.shrink(2.0)).text(pos2(br.left() + 8.0, br.top() + 28.0), Align2::LEFT_CENTER, now, f(12.0), col);
                    if sel && self.scroll_to_slot > 0 { bresp.scroll_to_me(Some(egui::Align::Center)); self.scroll_to_slot -= 1; ui.ctx().request_repaint(); }
                    let loops = Self::entry_info(&self.base_lmt[self.file()], s).map(|x| x.1 >= 0).unwrap_or(false);
                    let bresp = bresp.on_hover_text(if loops { "repeats while you hold the gesture: put a long dance here" } else { "plays once" });
                    if bresp.clicked() { if self.slot != s { self.slot = s; self.loop_on = self.default_loop(); self.ot = 0.0; } self.show_orig = true; self.playing = true; }
                    if bresp.double_clicked() { self.renaming = Some((s, self.slot_name(s))); }
                }
                // a click on the row (not on a part) picks the loop part, where a dance usually goes
                if resp.clicked() { let s = parts.iter().find(|x| x.0.to_lowercase().contains("loop")).unwrap_or(&parts[0]).1; if self.slot != s { self.slot = s; self.loop_on = self.default_loop(); self.ot = 0.0; } self.show_orig = true; self.playing = true; }
                continue;
            }
            let (n, s) = g.0;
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
        ui.horizontal_wrapped(|ui| {
            let one = self.vmd.as_ref().map(|v| v.1.last_frame == 0).unwrap_or(false);
            ui.add_enabled_ui(!one, |ui| { ui.checkbox(&mut self.still, egui::RichText::new("Still pose (frame shown)").font(f(14.0))); });
            let split = self.split_parts().is_some();
            ui.add_enabled_ui(!self.still && !split, |ui| { if ui.checkbox(&mut self.loop_on, egui::RichText::new("Loop").font(f(14.0))).changed() { self.save(); } });
            if ui.checkbox(&mut self.centre, egui::RichText::new("Start where the hunter stands").font(f(14.0))).changed() { self.dirty = true; self.save(); }
            if ui.checkbox(&mut self.lift, egui::RichText::new("Keep feet above the floor").font(f(14.0))).on_hover_text("where a foot goes under the floor, the whole body is lifted just enough, smoothly").changed() { self.dirty = true; self.save(); }
        });
        if ui.checkbox(&mut self.mirror, egui::RichText::new("Mirror (swap left and right)").font(f(14.0))).changed() { self.mvmd = None; self.dirty = true; }
        if !self.still && !self.loop_on && self.default_loop() && self.split_parts().is_none() && self.conv.is_some() {
            ui.label(egui::RichText::new("This row is the looping part of its gesture: without Loop the game skips your dance here. Keep Loop on, or to play a dance once use the gesture's split with \"Play once\".").font(f(12.0)).color(RED));
        }
        if let Some(parts) = self.group_of(self.slot) {
            let names = parts.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" / ");
            ui.checkbox(&mut self.split_on, egui::RichText::new(format!("Split the dance over {}", names)).font(f(14.0)))
                .on_hover_text("one dance, cut into pieces on the timeline (drag the dividers on the Dance track); each piece goes into its part. Off: the whole dance goes into the picked part only.");
            self.ensure_sec();
            if let Some(parts) = self.split_parts() {
                ui.checkbox(&mut self.play_once, egui::RichText::new(format!("Play once (no loop): the whole dance in {}", parts[0].0)).font(f(14.0)))
                    .on_hover_text(format!("the game's own {} is replaced by your whole dance (or the trimmed part); {} only hold its last pose, so nothing repeats", parts[0].0, parts[1..].iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" / ")));
            }
            if let (Some(parts), true) = (self.split_parts(), self.play_once) {
                let (a, e) = self.split_range();
                ui.label(egui::RichText::new(format!("{} {}-{} (entry {}), then {} hold{} the last pose", parts[0].0, secs_f(a as f64), secs_f(e as f64), parts[0].1, parts[1..].iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" / "), if parts.len() == 2 { "s" } else { "" })).font(f(12.0)).color(SKY_DEEP));
            } else if let Some(parts) = self.split_parts() {
                let b = self.sec_bounds();
                let txt = parts.iter().enumerate().map(|(i, p)| format!("{} {}-{} (entry {})", p.0, secs_f(b[i] as f64), secs_f(b[i + 1] as f64), p.1)).collect::<Vec<_>>().join("  ·  ");
                ui.label(egui::RichText::new(txt).font(f(12.0)).color(SKY_DEEP));
                // mark where a part starts at the play head
                let mut set = None;
                let mut fl = false;
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button(egui::RichText::new("Find loop").font(f(13.0))).on_hover_text("move the Loop part to where the dance repeats without a jump").clicked() { fl = true; }
                    for k in 1..parts.len() {
                        if ui.small_button(egui::RichText::new(format!("{} starts here", parts[k].0)).font(f(13.0))).on_hover_text(format!("the {} part starts at the play head ({})", parts[k].0, secs_f(self.t))).clicked() { set = Some(k - 1); }
                    }
                });
                if fl { self.find_loop(); }
                if let Some(k) = set {
                    let (ra, re) = self.split_range();
                    let lo = if k == 0 { ra + 2 } else { self.sec[k - 1] + 2 };
                    let hi = self.sec.get(k + 1).map(|x| x.saturating_sub(2)).unwrap_or(re.saturating_sub(2)).max(lo);
                    self.sec[k] = (((self.t / 2.0).round() * 2.0) as u32).clamp(lo, hi);
                }
            }
        }
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Zip name").font(f(14.0)).color(SUB));
            ui.add(egui::TextEdit::singleline(&mut self.mod_name).font(f(15.0)).desired_width(270.0));
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let can = self.conv.is_some() || !self.queue.is_empty();
            let label = if self.queue.is_empty() { "Make mod zip".to_string() } else { format!("Make mod zip ({})", self.queue.len()) };
            let b = egui::Button::new(egui::RichText::new(label).font(fb(17.0)).color(Color32::WHITE)).fill(if can { GREEN } else { Color32::GRAY }).min_size(vec2(170.0, 38.0)).rounding(8.0);
            if ui.add_enabled(can, b).on_hover_text(if self.queue.is_empty() { "makes a zip with the dance on screen in the picked row" } else { "makes one zip with every gesture in the list" }).clicked() { self.make_zip(); }
            if ui.add_enabled(self.conv.is_some(), egui::Button::new(egui::RichText::new("+ Add to list").font(fb(14.0))).min_size(vec2(0.0, 38.0)))
                .on_hover_text("keep this dance in this row and go on with another row (or another dance): one zip gets every gesture in the list").clicked() { self.queue_add(); }
            if ui.button(egui::RichText::new("Open out folder").font(f(14.0))).clicked() { let o = self.root.join("out"); let _ = std::fs::create_dir_all(&o); shell_open(&o); }
        });
        // the list: several gestures in one zip
        if !self.queue.is_empty() {
            let (mut del, mut go) = (None, None);
            egui::Frame::none().fill(PANEL).rounding(6.0).inner_margin(6.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("In the zip ({})", self.queue.len())).font(fb(14.0)));
                    if ui.small_button("Clear").on_hover_text("empty the list").clicked() { del = Some(usize::MAX); }
                });
                egui::ScrollArea::vertical().id_salt("zip_list").max_height(22.0 * 4.0).show(ui, |ui| {
                for (i, j) in self.queue.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.small_button("x").on_hover_text("take it out of the list").clicked() { del = Some(i); }
                        let txt = format!("{}  ←  {} ({}{})", j.what, if j.still { "still pose".to_string() } else { j.dance.clone() }, secs(j.frames), j.face.as_ref().map(|x| format!(", face {}", x)).unwrap_or_default() + &if j.snds.is_empty() { String::new() } else { format!(", {} sound{}", j.snds.len(), if j.snds.len() == 1 { "" } else { "s" }) });
                        if ui.add(egui::Label::new(egui::RichText::new(txt).font(f(13.0))).sense(Sense::click())).on_hover_text(format!("entry {}: click to show this row", j.slot)).clicked() { go = Some((j.kind, j.slot)); }
                    });
                }
                });
                let here = self.conv.is_some() && !self.queue.iter().any(|j| j.file == self.file() && j.slot == self.slot);
                if here { ui.label(egui::RichText::new("The dance on screen is not in the list: press + Add to list to put it in the zip too.").font(f(12.0)).color(SKY_DEEP)); }
            });
            if let Some(i) = del { if i == usize::MAX { self.queue.clear(); } else { self.queue.remove(i); } }
            if let Some((k, s)) = go { self.kind = k; self.slot = s; self.loop_on = self.default_loop(); self.scroll_to_slot = 6; self.ot = 0.0; }
        }
        // several dances in one zip: the next one is added to the zip just made
        if let Some(z) = self.last_zip.clone() {
            if self.base.as_ref() != Some(&z) {
                if ui.button(egui::RichText::new("Add the next dance to this zip").font(f(14.0))).on_hover_text(format!("the next zip you make adds its dance to {} (pick another row for it)", z.file_name().unwrap_or_default().to_string_lossy())).clicked() {
                    self.set_base(Some(z.clone())); self.batch = true;
                    self.mod_name = z.file_stem().unwrap_or_default().to_string_lossy().to_string();
                    self.status = (format!("The next dance goes into {} too: open it, pick a free row and make the zip.", z.file_name().unwrap_or_default().to_string_lossy()), false);
                }
            } else if self.batch {
                ui.label(egui::RichText::new(format!("Adding to {}", z.file_name().unwrap_or_default().to_string_lossy())).font(f(13.0)).color(SUB));
            }
        }
    }

    /// the game's own animation of the selected row (made when first needed)
    fn ensure_orig(&mut self) {
        let fi = self.file();
        // a gesture in parts (split on): all its parts one after another, as the game plays them
        let group = if self.split_on { self.group_of(self.slot) } else { None };
        let s = match &group { Some(p) => (1 << 20) + p[0].1, None => self.slot };
        if self.orig.as_ref().map(|x| x.0 == fi && x.1 == s).unwrap_or(false) { return; }
        self.orig_parts.clear();
        self.orig = match &group {
            None => convert::original(&self.hunter, &self.van[fi], s),
            Some(parts) => {
                let mut all: Option<Conv> = None;
                for p in parts {
                    let Some(c) = convert::original(&self.hunter, &self.van[fi], p.1) else { continue };
                    match &mut all {
                        None => { self.orig_parts.push((p.0.clone(), 0, c.frames)); all = Some(c); }
                        Some(a) => {
                            let off = a.frames;
                            a.poses.pop(); a.poses.extend(c.poses);
                            a.faces.extend(c.faces.iter().map(|x| (x.0 + off, x.1)));
                            a.frames += c.frames;
                            self.orig_parts.push((p.0.clone(), off, a.frames));
                        }
                    }
                }
                all
            }
        }.map(|c| (fi, s, c));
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
        for (v, t) in [(0u8, "Stick"), (1, "Male"), (2, "Female")] {
            if tu.selectable_label(self.saved.view == v, egui::RichText::new(t).font(f(14.0))).clicked() { self.saved.view = v; self.save(); }
        }
        let cname = self.body.as_ref().map(|m| { let n: String = m.name.chars().take(16).collect(); if m.name.chars().count() > 16 { format!("{}...", n) } else { n } }).unwrap_or("Character ...".into());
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
        let lanes = self.sounds.len().max(1) as f32;
        let bar_h = 225.0 + if lanes > 1.0 { 18.0 } else { 24.0 } * lanes;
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
        // follow: the camera keeps the dancer in the middle
        let fo = if self.follow { [hp.root[0], 0.0, hp.root[2]] } else { [0.0; 3] };
        let (cy, sy, cp, sp) = (self.yaw.cos(), self.yaw.sin(), self.pitch.cos(), self.pitch.sin());
        let mut scale = view.height() / 260.0;
        let mut org = pos2(view.center().x, view.bottom() - 40.0);
        let showing_model = self.saved.view != 0 && (self.saved.view != 3 || self.body.is_some());
        if self.closeup && showing_model {
            // the head fills the view
            if let Some(hi) = self.hunter.index_of(4) {
                let hd = crate::math::add(hp.wp[hi], hp.wr[hi].rot([0.0, 8.0, 0.0]));
                scale = view.height() / 38.0;
                let (x, y, z) = ((hd[0] - fo[0]) as f32, hd[1] as f32, (hd[2] - fo[2]) as f32);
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
            let (x, y, z) = ((w[0] - fo[0]) as f32, w[1] as f32, (w[2] - fo[2]) as f32);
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
        // soft shadow on the floor under the hips
        if !(self.closeup && showing_model) {
            let disc = |cx: f64, cz: f64, r: f64| -> Vec<Pos2> { (0..24).map(|i| { let a = i as f64 / 24.0 * std::f64::consts::TAU; proj([cx + r * a.cos(), 0.0, cz + r * a.sin()]) }).collect() };
            p.add(egui::Shape::convex_polygon(disc(hp.root[0], hp.root[2], 24.0), Color32::from_black_alpha(30), Stroke::NONE));
        }
        if (self.saved.view == 1 || self.saved.view == 2) && self.npc.as_ref().map(|x| x.0 != self.saved.view).unwrap_or(true) { self.npc = Some((self.saved.view, crate::model::Model::builtin(&self.hunter, self.saved.view))); }
        let shown = match self.saved.view { 1 | 2 => self.npc.as_ref().map(|x| &x.1), 3 => self.body.as_ref(), _ => None };
        let as_model = shown.is_some();
        let h = &self.hunter;
        let tctx = ui.ctx().clone();
        let draw_model = |m: &crate::model::Model, h: &Hunter, hp: &crate::retarget::HPose, fpose: &crate::faces::FacePose| {
            let lt = norm([-0.4, 0.7, 0.6]);
            // the colour textures (one atlas) go to the GPU once
            {
                let mut hs = m.handle.borrow_mut();
                if hs.is_none() { *hs = Some(tctx.load_texture(format!("{}_atlas", m.name), egui::ColorImage::from_rgba_unmultiplied([m.atlas.w, m.atlas.h], &m.atlas.rgba), egui::TextureOptions::LINEAR)); }
            }
            let atid = m.handle.borrow().as_ref().map(|x| x.id()).unwrap_or_default();
            let vs = |v: [f32; 3]| { let (x, y, z) = (v[0], v[1], v[2]); let x1 = x * cy + z * sy; let z1 = -x * sy + z * cy; [x1, y * cp - z1 * sp, z1 * cp + y * sp] };
            let lt32 = [lt[0] as f32, lt[1] as f32, lt[2] as f32];
            let t_0 = std::time::Instant::now();
            let mut tri: Vec<(f32, [Pos2; 3], [Color32; 3], [[f32; 2]; 3])> = m.posed(h, hp, fpose).into_iter().map(|t| {
                // where its corners sit in the atlas: the texture's corner moved to 0-1 (repeating textures), then into the texture's place
                let rc = m.rects.get(t.tex as usize);
                let base = if rc.is_none() { PALETTE[(t.class as usize).min(PALETTE.len() - 1)] } else { (255, 255, 255) };
                let uv: [[f32; 2]; 3] = match rc {
                    None => [m.white; 3],
                    Some(r) => {
                        let (fu, fv) = (t.uv.iter().map(|x| x[0]).fold(f32::MAX, f32::min).floor(), t.uv.iter().map(|x| x[1]).fold(f32::MAX, f32::min).floor());
                        t.uv.map(|x| [r[0] + (x[0] - fu).clamp(0.0, 1.0) * r[2], r[1] + (x[1] - fv).clamp(0.0, 1.0) * r[3]])
                    }
                };
                let mut cols = [Color32::WHITE; 3]; let mut d = 0.0;
                for k in 0..3 {
                    let nv = vs(t.n[k]);
                    let l = nv[0] * lt32[0] + nv[1] * lt32[1] + nv[2] * lt32[2];
                    let shade = 0.42 + 0.58 * l.abs();
                    cols[k] = Color32::from_rgb((base.0 as f32 * shade) as u8, (base.1 as f32 * shade) as u8, (base.2 as f32 * shade) as u8);
                    d += vs(t.p[k])[2];
                }
                let w = |v: [f32; 3]| [v[0] as f64, v[1] as f64, v[2] as f64];
                (d / 3.0, [proj(w(t.p[0])), proj(w(t.p[1])), proj(w(t.p[2]))], cols, uv)
            }).collect();
            let t_1 = t_0.elapsed();
            tri.sort_unstable_by(|x, y| x.0.total_cmp(&y.0));
            let t_2 = t_0.elapsed(); let ntri = tri.len(); let mut nb = 0;
            let mut mesh = egui::Mesh::with_texture(atid);
            for (_, q, cols, uv) in tri {
                if mesh.vertices.len() > 60000 {
                    p.add(egui::Shape::mesh(std::mem::replace(&mut mesh, egui::Mesh::with_texture(atid)))); nb += 1;
                }
                let i = mesh.vertices.len() as u32;
                for k in 0..3 { mesh.vertices.push(egui::epaint::Vertex { pos: q[k], uv: pos2(uv[k][0], uv[k][1]), color: cols[k] }); }
                mesh.add_triangle(i, i + 1, i + 2);
            }
            p.add(egui::Shape::mesh(mesh));
            if std::env::var("MC_PROF").is_ok() { eprintln!("PROF tris {} batches {} posed {:?} sort {:?} total {:?}", ntri, nb + 1, t_1, t_2 - t_1, t_0.elapsed()); }
        };
        if let Some(m) = shown { draw_model(m, h, hp, &fpose); }
        if !as_model { for (i, b) in h.sk.iter().enumerate() {
            let Some(pi) = b.parent else { continue };
            if !draw_bone(b.id) || !draw_bone(h.sk[pi].id) { continue; }
            let col = side(b.id);
            let w = if b.id >= 31 && b.id <= 63 && !(40..=40).contains(&b.id) && b.id != 57 { 2.0f32 } else { 5.0 };
            p.line_segment([proj(hp.wp[pi]), proj(hp.wp[i])], Stroke::new(w, col));
        } }
        // ghosts: where the body was 1/5 and 2/5 of a second ago
        if self.ghosts { for (back, al) in [(24.0, 70u8), (12.0, 120u8)] {
            let gp = &c.poses[(((now_t - back).max(0.0) / 2.0).floor() as usize).min(c.poses.len() - 1)];
            for (i, b) in h.sk.iter().enumerate() {
                let Some(pi) = b.parent else { continue };
                if !draw_bone(b.id) || !draw_bone(h.sk[pi].id) { continue; }
                let col = side(b.id);
                p.line_segment([proj(gp.wp[pi]), proj(gp.wp[i])], Stroke::new(3.0f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), al)));
            }
        } }
        if let (false, Some(hi)) = (as_model, h.index_of(4)) {
            let top = crate::math::add(hp.wp[hi], hp.wr[hi].rot([0.0, 9.0, 2.0]));
            p.circle_filled(proj(top), 11.0 * scale, INK);
            let nose = crate::math::add(hp.wp[hi], hp.wr[hi].rot([0.0, 9.0, 14.0]));
            p.line_segment([proj(top), proj(nose)], Stroke::new(3.0f32, RED));
        }
        let hint: String = if as_model { format!("{}    (drag: turn, wheel: zoom, right-drag: move, double-click: reset){}", if orig_on { "The game's own animation for this row" } else { "Hunter preview" }, shown.map(|m| format!("
model: {}  (hair and cloth physics not simulated)", m.name)).unwrap_or_default()) } else if orig_on { "The game's own animation for this row    (drag: turn, wheel: zoom, right-drag: move, double-click: reset)   blue = left, orange = right, red = facing".to_string() } else { "Hunter preview    (drag: turn, wheel: zoom, right-drag: move, double-click: reset)   blue = left side, orange = right side, red = facing".to_string() };
        let hint = if self.export.is_some() { String::new() } else { hint };
        let g = p.layout_no_wrap(hint, f(13.0), SUB);
        let r = Rect::from_min_size(pos2(view.left() + 12.0, view.top() + 12.0), g.size()).expand(4.0);
        p.rect_filled(r, Rounding::same(4.0), PANEL.gamma_multiply(0.85));
        p.galley(pos2(view.left() + 12.0, view.top() + 12.0), g, SUB);
        if !orig_on && !c.notes.is_empty() && self.export.is_none() { p.text(pos2(view.left() + 12.0, r.bottom() + 6.0), Align2::LEFT_TOP, c.notes.join("\n"), f(12.0), SUB); }

        // feet under the floor right now
        if let (Some(ia), Some(ib)) = (h.index_of(17), h.index_of(21)) {
            let lo = hp.wp[ia][1].min(hp.wp[ib][1]) - self.feet_rest;
            if lo < -2.0 && !(self.closeup && showing_model) { p.text(pos2(view.left() + 12.0, view.bottom() - 18.0), Align2::LEFT_CENTER, format!("feet {:.0} cm under the floor", -lo), fb(13.0), RED); }
        }
        // camera: front / side / back / top, follow the dancer, ghosts
        let cam = Rect::from_min_max(pos2(view.right() - 420.0, view.bottom() - 34.0), pos2(view.right() - 8.0, view.bottom() - 4.0));
        let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(cam).layout(egui::Layout::right_to_left(egui::Align::Center)));
        if self.export.is_some() { cu.set_invisible(); }
        cu.checkbox(&mut self.ghosts, egui::RichText::new("Ghosts").font(f(13.0))).on_hover_text("faded copies of the last 2/5 second, to spot shaking");
        cu.checkbox(&mut self.follow, egui::RichText::new("Follow").font(f(13.0))).on_hover_text("the camera moves with the dancer");
        for (t, y, pi) in [("Top", 0.0f32, 1.2f32), ("Back", std::f32::consts::PI, 0.12), ("Side", std::f32::consts::FRAC_PI_2, 0.12), ("Front", 0.0, 0.12)] {
            if cu.small_button(egui::RichText::new(t).font(f(13.0))).clicked() { self.yaw = y; self.pitch = pi; self.zoom = 1.0; self.pan = egui::Vec2::ZERO; }
        }

        // ------------------------------------------------ timeline: transport, ruler, dance, faces, sounds, trim
        let frames = c.frames.max(1);
        let total = if orig_on { c.frames as f64 } else { self.full_end() };
        let faces = c.faces.clone();
        let mslot = orig_on as usize;
        let mkey = c.poses.as_ptr() as usize;
        let mnew = if self.mcache[mslot].0 != mkey { Some(motion_of(&c.poses)) } else { None };
        if let Some(m) = mnew { self.mcache[mslot] = (mkey, m); }
        self.view_rect = view;
        let tx0 = full.min.x + 88.0; let tx1 = full.max.x - 10.0; let tw = (tx1 - tx0).max(50.0);
        let tnow = now_t;
        let tc = self.tc_frames;
        // transport: play, frame steps, time, speed, loop, snap, timeline zoom
        let bar = Rect::from_min_max(pos2(full.min.x, view.max.y + 6.0), pos2(full.max.x, view.max.y + 42.0));
        let mut ui2 = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if ui2.add(egui::Button::new(egui::RichText::new(if self.playing { "Pause" } else { "Play" }).font(fb(15.0))).min_size(vec2(80.0, 32.0))).on_hover_text("Space · J back, K stop, L forward (press again: faster)").clicked() { self.playing = !self.playing; if self.speed < 0.0 { self.speed = 1.0; } }
        if ui2.add(egui::Button::new(egui::RichText::new("◀").font(f(13.0))).min_size(vec2(30.0, 30.0))).on_hover_text("one frame back (Left arrow; Shift+Left: one second; Up: the edit point before)").clicked() { self.step(-2.0); }
        if ui2.add(egui::Button::new(egui::RichText::new("▶").font(f(13.0))).min_size(vec2(30.0, 30.0))).on_hover_text("one frame on (Right arrow; Shift+Right: one second; Down: the next edit point)").clicked() { self.step(2.0); }
        ui2.add_space(6.0);
        let tlabel = if tc { format!("{} / {}", (tnow / 2.0).round() as u32, total as u32 / 2) } else { format!("{} / {}", secs_f(tnow), secs(total as u32)) };
        if ui2.add(egui::Label::new(egui::RichText::new(tlabel).font(f(15.0)).color(INK)).sense(Sense::click())).on_hover_text("click: show seconds or MMD frames (30 a second)").clicked() { self.tc_frames = !tc; }
        ui2.label(egui::RichText::new(if tc { "frames".to_string() } else { format!("frame {}", (tnow / 2.0).round() as u32) }).font(f(13.0)).color(SUB));
        ui2.add_space(8.0);
        egui::ComboBox::from_id_salt("speed").width(58.0).selected_text(egui::RichText::new(format!("{}x", self.speed)).font(f(13.0))).show_ui(&mut ui2, |ui| {
            for s in [0.25, 0.5, 1.0, 2.0] { ui.selectable_value(&mut self.speed, s, format!("{}x", s)); }
        }).response.on_hover_text("playback speed (sounds play at 1x only)");
        ui2.toggle_value(&mut self.repeat, egui::RichText::new("Loop").font(f(13.0))).on_hover_text("play again from the start at the end (the trim's start, when the dance is trimmed)");
        ui2.toggle_value(&mut self.snap_on, egui::RichText::new("Snap").font(f(13.0))).on_hover_text("dragged sounds, edges, face changes and trim handles stick to the play head, markers and each other (S)");
        ui2.add_space(8.0);
        ui2.label(egui::RichText::new("Zoom").font(f(13.0)).color(SUB));
        if ui2.small_button(" − ").on_hover_text("show more of the dance (mouse wheel on the timeline)").clicked() { self.tl_zoom = (self.tl_zoom / 1.6).max(1.0); }
        if ui2.small_button(" + ").on_hover_text("zoom in (mouse wheel on the timeline; Shift+wheel or right-drag on the ruler scrolls)").clicked() { self.tl_zoom = (self.tl_zoom * 1.6).min(400.0); }
        if ui2.small_button("Whole").on_hover_text("show the whole dance (\\)").clicked() { self.tl_zoom = 1.0; }
        if !orig_on {
            let past = self.sounds.iter().any(|s| !s.mute && s.end() > frames as f64 + 2.0);
            ui2.add_space(8.0);
            ui2.add_enabled_ui(past, |ui| { ui.toggle_value(&mut self.hold_end, egui::RichText::new("Hold end").font(f(13.0))) })
                .inner.on_hover_text("a sound plays on past the dance: the hunter holds the last pose until it ends (the gesture gets longer). Off: sounds stop where the dance ends.")
                .on_disabled_hover_text("for sounds that go on past the end of the dance");
        }

        // the part of the dance the timeline shows
        let win = (total / self.tl_zoom).clamp(30.0f64.min(total.max(1.0)), total.max(1.0));
        let mut v0 = self.tl_v0;
        if self.playing && (tnow < v0 || tnow > v0 + win) { v0 = if self.speed < 0.0 { tnow - win * 0.95 } else { tnow - win * 0.05 }; }
        // the play head jumped out of sight (keys, Home/End): bring it into view
        if !self.playing && (tnow - self.tl_last_t).abs() > 0.5 && (tnow < v0 || tnow > v0 + win) { v0 = tnow - win * 0.5; }
        self.tl_last_t = tnow;
        v0 = v0.clamp(0.0, (total - win).max(0.0));
        self.tl_v0 = v0;
        let xat = move |fr: f64| tx0 + ((fr - v0) / win) as f32 * tw;
        let fr_at = move |x: f32| (v0 + ((x - tx0) / tw) as f64 * win).clamp(0.0, total);
        let lp = ui.painter().clone();
        let tp = ui.painter().with_clip_rect(Rect::from_min_max(pos2(tx0 - 1.0, bar.max.y), pos2(tx1 + 1.0, full.max.y)));
        let seek = |s: &mut Self, fr: f64| { let fr = fr.round(); if orig_on { s.ot = fr; } else { s.t = fr; } s.playing = false; };

        // ruler: time ticks, markers (M), trim handles; click or drag to move the play head, right-drag to scroll
        let ruler = Rect::from_min_max(pos2(tx0, bar.max.y + 2.0), pos2(tx1, bar.max.y + 20.0));
        let rr = ui.allocate_rect(ruler, Sense::click_and_drag());
        tp.rect_filled(ruler, Rounding::same(3.0), PANEL);
        let step_s = [0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0].into_iter().find(|s| (*s * 60.0 / win) as f32 * tw >= 60.0).unwrap_or(120.0);
        let mut s = (v0 / 60.0 / step_s).floor() * step_s;
        while s * 60.0 <= v0 + win {
            let x = xat(s * 60.0);
            tp.line_segment([pos2(x, ruler.bottom() - 6.0), pos2(x, ruler.bottom())], Stroke::new(1.0f32, SUB));
            tp.text(pos2(x + 3.0, ruler.center().y - 2.0), Align2::LEFT_CENTER, if tc { format!("{}", (s * 30.0).round() as u32) } else { tick_label(s) }, f(11.0), SUB);
            s += step_s;
        }
        for &m in &self.markers {
            let x = xat(m as f64);
            if x < tx0 - 6.0 || x > tx1 + 6.0 { continue; }
            tp.add(egui::Shape::convex_polygon(vec![pos2(x - 5.0, ruler.top()), pos2(x + 5.0, ruler.top()), pos2(x + 5.0, ruler.top() + 7.0), pos2(x, ruler.top() + 12.0), pos2(x - 5.0, ruler.top() + 7.0)], Color32::from_rgb(0xF2, 0xB1, 0x2C), Stroke::NONE));
        }
        let near_mark = |x: f32| -> Option<bool> { let (a, b) = self.mark?; if (xat(a as f64) - x).abs() < 7.0 { Some(true) } else if (xat(b as f64) - x).abs() < 7.0 { Some(false) } else { None } };
        if let Some(hp) = rr.hover_pos() { if near_mark(hp.x).is_some() && !orig_on { ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal); } }
        if rr.drag_started_by(egui::PointerButton::Primary) && !orig_on {
            if let Some(w) = rr.interact_pointer_pos().and_then(|p| near_mark(p.x)) { self.push_undo(); self.drag = Some(Drag::Mark(w)); }
        }
        if let Some(pp) = rr.interact_pointer_pos() { if (rr.clicked() || rr.dragged_by(egui::PointerButton::Primary)) && self.drag.is_none() { seek(self, fr_at(pp.x)); } }
        if rr.dragged_by(egui::PointerButton::Secondary) || rr.dragged_by(egui::PointerButton::Middle) { self.tl_v0 = (v0 - (rr.drag_delta().x / tw) as f64 * win).max(0.0); }
        rr.on_hover_text("click: move the play head · drag the blue handles: trim · M: marker · wheel: zoom · right-drag: scroll");

        // dance lane: how much the body moves, to find the beats and the big moves
        let dlane = Rect::from_min_max(pos2(tx0, ruler.bottom() + 3.0), pos2(tx1, ruler.bottom() + 23.0));
        let dresp = ui.allocate_rect(dlane, Sense::click_and_drag());
        lp.text(pos2(bar.min.x, dlane.center().y), Align2::LEFT_CENTER, "Dance", fb(14.0), INK);
        tp.rect_filled(dlane, Rounding::same(3.0), PANEL);
        {
            let mo = &self.mcache[mslot].1;
            let mut x = tx0;
            while x < tx1 {
                let (a, b) = (fr_at(x), fr_at(x + 2.0));
                let (ia, ib) = ((a / 2.0) as usize, ((b / 2.0) as usize).max((a / 2.0) as usize + 1));
                let v = mo.get(ia.min(mo.len())..ib.min(mo.len())).and_then(|s| s.iter().max().copied()).unwrap_or(0);
                if v > 0 { let hh = v as f32 / 255.0 * (dlane.height() - 3.0); tp.line_segment([pos2(x, dlane.bottom() - 1.0), pos2(x, dlane.bottom() - 1.0 - hh)], Stroke::new(1.5f32, Color32::from_rgb(0x7F, 0xB8, 0xE0))); }
                x += 2.0;
            }
        }
        // a gesture in parts: the pieces of the dance, one per part, with dividers to drag
        let parts = if orig_on { None } else { self.ensure_sec(); self.split_parts() };
        let mut near_sec = None;
        let orig_bands = if orig_on && !self.orig_parts.is_empty() && self.orig.as_ref().map(|o| o.1 >= 1 << 20).unwrap_or(false) { Some(self.orig_parts.clone()) } else { None };
        let bands: Option<(Vec<String>, Vec<u32>)> = if let Some(op) = &orig_bands {
            let mut b: Vec<u32> = op.iter().map(|x| x.1).collect(); b.push(op.last().map(|x| x.2).unwrap_or(0));
            Some((op.iter().map(|x| x.0.clone()).collect(), b))
        } else if self.play_once { parts.as_ref().map(|p| { let (a, e) = self.split_range(); (vec![format!("{} (plays once, then the last pose is held)", p[0].0)], vec![a, e]) }) }
        else { parts.as_ref().map(|p| (p.iter().map(|x| x.0.clone()).collect(), self.sec_bounds())) };
        if let Some((names, b)) = &bands {
            let parts = names;
            let cols = [Color32::from_rgb(0x2E, 0xB8, 0x6E), Color32::from_rgb(0x2C, 0x8E, 0xE0), Color32::from_rgb(0xF0, 0x8A, 0x24), Color32::from_rgb(0xB0, 0x5C, 0xD8)];
            for (i, p) in parts.iter().enumerate() {
                let p = (p.clone(),);
                let (xa, xb) = (xat(b[i] as f64).max(tx0), xat(b[i + 1] as f64).min(tx1));
                if xb <= xa { continue; }
                let r = Rect::from_min_max(pos2(xa, dlane.top()), pos2(xb, dlane.bottom()));
                tp.rect_filled(r, Rounding::ZERO, cols[i % 4].gamma_multiply(0.16));
                tp.line_segment([pos2(xa, dlane.top() + 1.0), pos2(xb, dlane.top() + 1.0)], Stroke::new(3.0f32, cols[i % 4]));
                tp.with_clip_rect(r.intersect(tp.clip_rect())).text(pos2(xa + 4.0, dlane.top() + 3.0), Align2::LEFT_TOP, &p.0, fb(11.0), cols[i % 4].gamma_multiply(0.9));
            }
            let divs: Vec<u32> = if orig_bands.is_some() || self.play_once { vec![] } else { self.sec.clone() };
            for k in 0..divs.len() { let d = divs[k];
                let x = xat(d as f64);
                if x < tx0 - 4.0 || x > tx1 + 4.0 { continue; }
                tp.line_segment([pos2(x, dlane.top() - 2.0), pos2(x, dlane.bottom() + 2.0)], Stroke::new(2.5f32, INK));
                tp.rect_filled(Rect::from_center_size(pos2(x, dlane.center().y), vec2(7.0, 12.0)), Rounding::same(2.0), INK);
                if let Some(hp) = dresp.hover_pos().or(dresp.interact_pointer_pos()) { if (hp.x - x).abs() < 6.0 { near_sec = Some(k); } }
            }
            if near_sec.is_some() { ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal); }
            if dresp.drag_started_by(egui::PointerButton::Primary) { if let Some(k) = near_sec { self.drag = Some(Drag::Sec(k)); } }
        }
        if let Some(pt) = dresp.interact_pointer_pos() { if (dresp.clicked() || dresp.dragged_by(egui::PointerButton::Primary)) && self.drag.is_none() { seek(self, fr_at(pt.x)); } }
        dresp.on_hover_text(if parts.is_some() { "the dance in pieces, one per part of the gesture: drag the black dividers to choose where each part starts" } else { "how much the body moves: tall = big or fast moves (line sounds and faces up with them)" });

        // face strip: one block per expression; drag a block's left edge to move that change, right-click for the face menu
        let strip = Rect::from_min_max(pos2(tx0, dlane.bottom() + 3.0), pos2(tx1, dlane.bottom() + 27.0));
        let sresp = ui.allocate_rect(strip, Sense::click_and_drag());
        lp.text(pos2(bar.min.x, strip.center().y), Align2::LEFT_CENTER, "Faces", fb(14.0), INK);
        tp.rect_filled(strip, Rounding::same(4.0), PANEL);
        let ev: Vec<(u32, u32)> = if faces.is_empty() { vec![(0, 125)] } else { faces.clone() };
        for (i, &(f0, id)) in ev.iter().enumerate() {
            let f1 = ev.get(i + 1).map(|x| x.0).unwrap_or(frames);
            if (f1 as f64) < v0 || (f0 as f64) > v0 + win { continue; }
            let r = Rect::from_min_max(pos2(xat(f0 as f64).max(tx0), strip.top()), pos2(xat(f1 as f64).min(tx1).max(xat(f0 as f64) + 1.0), strip.bottom()));
            tp.rect_filled(r.shrink2(vec2(0.5, 0.0)), Rounding::same(3.0), face_col(id));
            if matches!(self.drag, Some(Drag::Face(j)) if j == i) { tp.line_segment([pos2(r.left(), r.top()), pos2(r.left(), r.bottom())], Stroke::new(2.0f32, INK)); }
            if r.width() > 28.0 {
                let nm = crate::faces::face_name(id);
                let txt = if nm.is_empty() || r.width() < 90.0 { format!("{}", id) } else { format!("{} {}", id, nm) };
                tp.with_clip_rect(r.intersect(tp.clip_rect())).text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, txt, f(12.0), INK);
            }
        }
        // which face change edge is near the mouse (not the first one, at 0)
        let near_face = |x: f32| -> Option<usize> { ev.iter().enumerate().skip(1).filter(|(_, e)| (xat(e.0 as f64) - x).abs() < 5.0).map(|(i, _)| i).next() };
        let on_faces = !orig_on && !faces.is_empty();
        if let Some(hp) = sresp.hover_pos() {
            if on_faces && near_face(hp.x).is_some() { ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal); }
            let fr = fr_at(hp.x);
            let i = ev.partition_point(|e| (e.0 as f64) <= fr).saturating_sub(1);
            let f1 = ev.get(i + 1).map(|x| x.0).unwrap_or(frames);
            if self.drag.is_none() { sresp.clone().on_hover_text_at_pointer(format!("{}\n{} - {}{}", face_label(ev[i].1), self.tfmt(ev[i].0 as f64), self.tfmt(f1 as f64), if orig_on { "" } else { "\ndrag a block's edge to move it · right-click: change the face" })); }
        }
        if sresp.drag_started_by(egui::PointerButton::Primary) && on_faces {
            if let Some(i) = sresp.interact_pointer_pos().and_then(|p| near_face(p.x)) { self.push_undo(); self.drag = Some(Drag::Face(i)); }
        }
        if let Some(pt) = sresp.interact_pointer_pos() { if (sresp.clicked() || sresp.dragged_by(egui::PointerButton::Primary)) && self.drag.is_none() { seek(self, fr_at(pt.x)); } }
        if sresp.secondary_clicked() { if let Some(pt) = sresp.interact_pointer_pos() { self.ctx_t = fr_at(pt.x); } }
        if !orig_on {
            let ct = ((self.ctx_t / 2.0).round() * 2.0) as u32;
            sresp.context_menu(|ui| {
                let i = ev.partition_point(|e| e.0 <= ct).saturating_sub(1);
                ui.label(egui::RichText::new(format!("Face from {} on:", self.tfmt(ct as f64))).font(fb(13.0)));
                let ids = self.facelib.ids.clone();
                if let Some(id) = face_picker(ui, &mut self.face_filter, &ids, ev[i].1, &mut self.face_hover) { self.set_face_at(ct, id); ui.close_menu(); }
                ui.separator();
                if ui.add_enabled(ev[i].0 > 0 && !faces.is_empty(), egui::Button::new("Remove this change")).on_hover_text("the face before it carries on").clicked() { self.remove_face_change(i); ui.close_menu(); }
                if ui.button("Move the play head here").clicked() { self.t = ct as f64; self.playing = false; ui.close_menu(); }
            });
        }

        // face editing (your dance only)
        let row = Rect::from_min_max(pos2(bar.min.x, strip.bottom() + 4.0), pos2(full.max.x, strip.bottom() + 36.0));
        let mut ui3 = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let cur = crate::faces::id_at(&faces, tnow).0;
        if !sresp.context_menu_opened() { self.face_hover = None; }
        if orig_on {
            ui3.label(egui::RichText::new(format!("Face now: {}  (the game's own; switch to \"Your dance\" to edit faces)", face_label(cur))).font(f(14.0)).color(SUB));
        } else {
            ui3.label(egui::RichText::new("Face here:").font(f(14.0)).color(SUB));
            let fb_ = ui3.add(egui::Button::new(egui::RichText::new(format!("{}  ▼", face_label(cur))).font(f(14.0))).min_size(vec2(230.0, 0.0))).on_hover_text("the face from the play head on (until the next change); type to search");
            let pid = ui3.make_persistent_id("face_pick_popup");
            if fb_.clicked() { ui3.memory_mut(|m| m.toggle_popup(pid)); }
            let fnow = ((tnow / 2.0).round() * 2.0) as u32;
            let ids = self.facelib.ids.clone();
            let mut pick: Option<u32> = None;
            egui::popup_below_widget(&ui3, pid, &fb_, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                ui.set_min_width(260.0);
                if let Some(id) = face_picker(ui, &mut self.face_filter, &ids, cur, &mut self.face_hover) { pick = Some(id); }
            });
            if let Some(id) = pick { self.set_face_at(fnow, id); ui3.memory_mut(|m| m.close_popup()); }
            let prev_change = faces.iter().rposition(|x| x.0 > 0 && (x.0 as f64) <= tnow);
            if ui3.add_enabled(prev_change.is_some(), egui::Button::new(egui::RichText::new("Remove this change").font(f(14.0)))).on_hover_text("the face before it carries on").clicked() {
                let at = faces.iter().position(|x| x.0 == fnow && x.0 > 0);
                self.remove_face_change(at.or(prev_change).unwrap());
            }
            if ui3.add_enabled(self.face_edited, egui::Button::new(egui::RichText::new("Automatic faces").font(f(14.0)))).on_hover_text("drop your changes and use the faces made from the MMD face keys").clicked() { self.push_undo(); self.face_edited = false; self.dirty = true; }
            if ui3.button(egui::RichText::new("Face rules ...").font(f(14.0))).on_hover_text("which game face each MMD face becomes").clicked() { self.rules_open = !self.rules_open; }
        }
        ui3.add_space(8.0);
        ui3.add_enabled_ui(showing_model, |ui| { ui.checkbox(&mut self.closeup, egui::RichText::new("Face close-up").font(f(14.0))); });

        // timeline zoom / scroll with the wheel anywhere over the strips
        let lanes = self.sounds.len().max(1);
        let lane_h = if lanes > 1 { 18.0 } else { 24.0 };
        let tl_area = Rect::from_min_max(pos2(tx0, ruler.top()), pos2(tx1, row.bottom() + 6.0 + lane_h * lanes as f32));
        if ui.rect_contains_pointer(tl_area) {
            let (dy, dx, shift) = ui.input(|i| (i.raw_scroll_delta.y, i.raw_scroll_delta.x, i.modifiers.shift));
            if dx != 0.0 || (shift && dy != 0.0) { self.tl_v0 = (v0 - ((dx + dy) / tw) as f64 * win).max(0.0); }
            else if dy != 0.0 {
                if let Some(m) = ui.ctx().pointer_hover_pos() {
                    let fm = fr_at(m.x);
                    self.tl_zoom = (self.tl_zoom * (dy as f64 * 0.003).exp()).clamp(1.0, 400.0);
                    let nw = (total / self.tl_zoom).clamp(30.0f64.min(total.max(1.0)), total.max(1.0));
                    self.tl_v0 = (fm - ((m.x - tx0) / tw) as f64 * nw).max(0.0);
                }
            }
        }
        // outside the trimmed part is greyed; the trim edges have handles on the ruler
        let mark = self.mark;
        let shade = |r: Rect| {
            if let Some((a, b)) = mark {
                let (xa, xb) = (xat(a as f64), xat(b as f64));
                if xa > r.left() { tp.rect_filled(Rect::from_min_max(r.min, pos2(xa.min(r.right()), r.bottom())), Rounding::ZERO, Color32::from_black_alpha(40)); }
                if xb < r.right() { tp.rect_filled(Rect::from_min_max(pos2(xb.max(r.left()), r.top()), r.max), Rounding::ZERO, Color32::from_black_alpha(40)); }
                for x in [xa, xb] { if x >= r.left() && x <= r.right() { tp.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(2.0f32, SKY_DEEP)); } }
            }
        };
        shade(ruler); shade(dlane); shade(strip);
        // past the dance: the last pose held while the sounds finish
        if !orig_on && total > frames as f64 + 1.0 {
            let (xa, xb) = (xat(frames as f64).max(tx0), xat(total).min(tx1));
            if xb > xa {
                for r in [dlane, strip] {
                    let rr = Rect::from_min_max(pos2(xa, r.top()), pos2(xb, r.bottom()));
                    tp.rect_filled(rr, Rounding::same(3.0), Color32::from_rgb(0xE4, 0xEA, 0xF0));
                    let hp = tp.with_clip_rect(rr.intersect(tp.clip_rect()));
                    let mut x = xa - r.height();
                    while x < xb { hp.line_segment([pos2(x, r.bottom()), pos2(x + r.height(), r.top())], Stroke::new(1.0f32, Color32::from_rgb(0xC6, 0xD2, 0xDE))); x += 7.0; }
                }
                if xb - xa > 110.0 { tp.text(pos2(xa + 6.0, dlane.center().y), Align2::LEFT_CENTER, "last pose held", f(11.0), SUB); }
            }
        }
        if let Some((a, b)) = self.mark {
            for (x, l) in [(xat(a as f64), true), (xat(b as f64), false)] {
                if x < tx0 - 8.0 || x > tx1 + 8.0 { continue; }
                let w = if l { 7.0 } else { -7.0 };
                tp.add(egui::Shape::convex_polygon(if l { vec![pos2(x, ruler.top()), pos2(x + w, ruler.top()), pos2(x, ruler.bottom())] } else { vec![pos2(x + w, ruler.top()), pos2(x, ruler.top()), pos2(x, ruler.bottom())] }, SKY_DEEP, Stroke::NONE));
            }
        }
        // mouse position line (skimming) with its time
        let mouse = ui.ctx().pointer_hover_pos();
        let skim = |bottom: f32| {
            if let Some(m) = mouse { if tl_area.contains(m) || ruler.contains(m) {
                tp.line_segment([pos2(m.x, ruler.top()), pos2(m.x, bottom)], Stroke::new(1.0f32, Color32::from_black_alpha(70)));
            } }
        };
        if orig_on {
            skim(strip.bottom());
            tp.line_segment([pos2(xat(tnow), ruler.top()), pos2(xat(tnow), strip.bottom() + 3.0)], Stroke::new(2.0f32, RED));
            self.drag_update(ui, &fr_at, &ev, frames, tnow, win / tw as f64);
            return;
        }

        // sounds: one lane per sound with its waveform; drag the middle to move it, an edge to trim, a top corner to fade
        let sstrip = Rect::from_min_max(pos2(tx0, row.bottom() + 6.0), pos2(tx1, row.bottom() + 6.0 + lane_h * lanes as f32));
        let sr = ui.allocate_rect(sstrip, Sense::click_and_drag());
        lp.text(pos2(bar.min.x, if self.sounds.len() > 1 { sstrip.top() - 2.0 + lane_h * 0.5 } else { sstrip.center().y }), Align2::LEFT_CENTER, "Sounds", fb(14.0), INK);
        tp.rect_filled(sstrip, Rounding::same(4.0), PANEL);
        // lane headers: mute
        for k in 0..self.sounds.len() {
            let y = sstrip.top() + lane_h * k as f32;
            let r = Rect::from_min_size(pos2(tx0 - 24.0, y + (lane_h - 16.0) * 0.5), vec2(20.0, 16.0));
            let m = self.sounds[k].mute;
            if ui.put(r, egui::SelectableLabel::new(m, egui::RichText::new("M").font(fb(11.0)).color(if m { RED } else { SUB }))).on_hover_text(if m { "muted: not heard and not in the zip (click to hear it again)" } else { "mute this sound (not heard, not in the zip)" }).clicked() { self.push_undo(); self.sounds[k].mute = !m; }
        }
        let cols = [Color32::from_rgb(0xA8, 0xD8, 0xF0), Color32::from_rgb(0xC8, 0xE6, 0xB4), Color32::from_rgb(0xF6, 0xD2, 0xA8), Color32::from_rgb(0xE0, 0xC4, 0xF0), Color32::from_rgb(0xF4, 0xB8, 0xC0)];
        let mut bars: Vec<(usize, Rect)> = vec![];
        for (k, sn) in self.sounds.iter().enumerate() {
            let (f0, f1) = (sn.at as f64, sn.end());
            let r = Rect::from_min_max(pos2(xat(f0), sstrip.top() + lane_h * k as f32), pos2(xat(f1).max(xat(f0) + 2.0), sstrip.top() + lane_h * (k + 1) as f32));
            bars.push((k, r));
            if f1 < v0 || f0 > v0 + win { continue; }
            let col = if sn.mute { Color32::from_gray(215) } else { cols[k % 5] };
            tp.rect_filled(r.shrink2(vec2(0.5, 1.0)), Rounding::same(3.0), col);
            // waveform: loudness every 2 pixels (louder with the volume, quieter in the fades)
            let wc = Color32::from_rgb((col.r() as f32 * 0.55) as u8, (col.g() as f32 * 0.55) as u8, (col.b() as f32 * 0.55) as u8);
            let mut x = r.left().max(tx0);
            while x < r.right().min(tx1) {
                let fr = fr_at(x);
                if let Some(pk) = sn.peak_at(fr) {
                    let hh = ((pk as f32 / 255.0) * sn.vol * sn.gain_at(fr)).min(1.0) * (r.height() - 4.0) * 0.5;
                    tp.line_segment([pos2(x, r.center().y - hh), pos2(x, r.center().y + hh)], Stroke::new(1.0f32, wc));
                }
                x += 2.0;
            }
            // fades: the ramp and its handle at the top corners
            let (xi, xo) = (xat(f0 + sn.fi * 60.0), xat(f1 - sn.fo * 60.0));
            if sn.fi > 0.0 { tp.line_segment([pos2(r.left(), r.bottom() - 1.0), pos2(xi, r.top() + 1.0)], Stroke::new(1.5f32, INK)); }
            if sn.fo > 0.0 { tp.line_segment([pos2(xo, r.top() + 1.0), pos2(r.right(), r.bottom() - 1.0)], Stroke::new(1.5f32, INK)); }
            if r.width() > 24.0 { for x in [xi, xo] { tp.rect_filled(Rect::from_center_size(pos2(x, r.top() + 3.5), vec2(6.0, 6.0)), Rounding::same(1.0), Color32::WHITE); tp.rect_stroke(Rect::from_center_size(pos2(x, r.top() + 3.5), vec2(6.0, 6.0)), Rounding::same(1.0), Stroke::new(1.0f32, INK)); } }
            if self.snd_sel == Some(k) { tp.rect_stroke(r, Rounding::same(3.0), Stroke::new(2.0f32, INK)); }
            if r.width() > 40.0 && lane_h >= 12.0 { tp.with_clip_rect(r.intersect(tp.clip_rect())).text(pos2(r.left().max(tx0) + 4.0, r.center().y + 1.0), Align2::LEFT_CENTER, &sn.clip.name, f(11.0), INK); }
        }
        shade(sstrip);
        skim(sstrip.bottom());
        tp.line_segment([pos2(xat(tnow), ruler.top()), pos2(xat(tnow), sstrip.bottom() + 3.0)], Stroke::new(2.0f32, RED));
        // what part of a sound bar is under the mouse
        let hit = |pt: Pos2| -> Option<Drag> {
            let &(k, r) = bars.iter().rev().find(|(_, r)| r.expand2(vec2(4.0, 0.0)).contains(pt))?;
            let sn = &self.sounds[k];
            let (xi, xo) = (xat(sn.at as f64 + sn.fi * 60.0), xat(sn.end() - sn.fo * 60.0));
            if r.width() > 24.0 && pt.y < r.top() + 8.0 { if (pt.x - xi).abs() < 6.0 { return Some(Drag::FadeIn(k)); } if (pt.x - xo).abs() < 6.0 { return Some(Drag::FadeOut(k)); } }
            if (pt.x - r.left()).abs() < 5.0 { return Some(Drag::SndL(k)); }
            if (pt.x - r.right()).abs() < 5.0 { return Some(Drag::SndR(k)); }
            Some(Drag::Snd(k, fr_at(pt.x) - sn.at as f64))
        };
        if let Some(hp) = sr.hover_pos() {
            match self.drag.or_else(|| hit(hp)) {
                Some(Drag::SndL(_)) | Some(Drag::SndR(_)) => ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal),
                Some(Drag::FadeIn(_)) | Some(Drag::FadeOut(_)) => ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn),
                Some(Drag::Snd(..)) => ui.ctx().set_cursor_icon(if self.drag.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab }),
                _ => {}
            }
        }
        if sr.drag_started_by(egui::PointerButton::Primary) {
            if let Some(d) = sr.interact_pointer_pos().and_then(|p| hit(p)) {
                self.push_undo();
                let (Drag::Snd(k, _) | Drag::SndL(k) | Drag::SndR(k) | Drag::FadeIn(k) | Drag::FadeOut(k)) = d else { unreachable!() };
                self.snd_sel = Some(k); self.drag = Some(d);
            }
        }
        if let Some(pt) = sr.interact_pointer_pos() {
            if sr.clicked() {
                match bars.iter().rev().find(|(_, r)| r.contains(pt)) { Some(&(k, _)) => self.snd_sel = Some(k), None => { self.snd_sel = None; seek(self, fr_at(pt.x)); } }
            } else if sr.dragged_by(egui::PointerButton::Primary) && self.drag.is_none() { seek(self, fr_at(pt.x)); }
        }
        if sr.secondary_clicked() { if let Some(pt) = sr.interact_pointer_pos() { self.ctx_t = fr_at(pt.x); self.ctx_snd = bars.iter().rev().find(|(_, r)| r.contains(pt)).map(|x| x.0); if self.ctx_snd.is_some() { self.snd_sel = self.ctx_snd; } } }
        sr.context_menu(|ui| {
            let ct = self.ctx_t;
            match self.ctx_snd.filter(|&k| k < self.sounds.len()) {
                Some(k) => {
                    ui.label(egui::RichText::new(self.sounds[k].clip.name.clone()).font(fb(13.0)));
                    let inside = ct > self.sounds[k].at as f64 + 1.0 && ct < self.sounds[k].end() - 1.0;
                    if ui.add_enabled(inside && self.sounds.len() < crate::sound::MAX_SOUNDS, egui::Button::new("Split here")).on_hover_text("cut it in two where you clicked (Ctrl+B splits at the play head)").clicked() { self.split_sound(k, ct); ui.close_menu(); }
                    if ui.add_enabled(inside, egui::Button::new("Trim start here")).clicked() { self.trim_sound(k, true, ct); ui.close_menu(); }
                    if ui.add_enabled(inside, egui::Button::new("Trim end here")).clicked() { self.trim_sound(k, false, ct); ui.close_menu(); }
                    if ui.button("Start it at the play head").clicked() { self.push_undo(); self.sounds[k].at = (tnow.round() as u32).max(1); ui.close_menu(); }
                    if ui.button("Fade in and out (0.5 s)").clicked() { self.push_undo(); let s = &mut self.sounds[k]; s.fi = 0.5f64.min(s.len / 3.0); s.fo = 0.5f64.min(s.len / 3.0); ui.close_menu(); }
                    if ui.add_enabled(self.sounds[k].fi > 0.0 || self.sounds[k].fo > 0.0, egui::Button::new("No fades")).clicked() { self.push_undo(); self.sounds[k].fi = 0.0; self.sounds[k].fo = 0.0; ui.close_menu(); }
                    if ui.button(if self.sounds[k].mute { "Unmute" } else { "Mute" }).clicked() { self.push_undo(); self.sounds[k].mute = !self.sounds[k].mute; ui.close_menu(); }
                    if ui.add_enabled(self.sounds.len() < crate::sound::MAX_SOUNDS, egui::Button::new("Duplicate")).on_hover_text("a copy right after it").clicked() { self.push_undo(); let mut d = self.sounds[k].clone(); d.at = self.sounds[k].end().round() as u32; self.sounds.push(d); ui.close_menu(); }
                    ui.separator();
                    if ui.button("Remove").clicked() { self.push_undo(); self.sounds.remove(k); self.snd_sel = None; ui.close_menu(); }
                }
                None => {
                    if ui.add_enabled(self.sounds.len() < crate::sound::MAX_SOUNDS, egui::Button::new("Add sound here ...")).clicked() {
                        ui.close_menu();
                        if let Some(p) = open_dialog("Sound\0*.wav;*.mp3;*.ogg;*.flac;*.m4a;*.aac;*.opus;*.wma\0\0", "Pick a sound to play in the gesture").into_iter().next() {
                            self.status = match self.add_sound(&p, (ct.round() as u32).max(1)) { Ok(s) => (s, false), Err(e) => (e, true) };
                        }
                    }
                }
            }
        });
        self.drag_update(ui, &fr_at, &ev, frames, tnow, win / tw as f64);

        // sound buttons: add, move to the play head, remove; volume and nudge for the picked one
        let srow = Rect::from_min_max(pos2(bar.min.x, sstrip.bottom() + 4.0), pos2(full.max.x, sstrip.bottom() + 36.0));
        let mut ui4 = ui.new_child(egui::UiBuilder::new().max_rect(srow).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let fnow = (tnow.round() as u32).max(1);
        if ui4.add_enabled(self.sounds.len() < crate::sound::MAX_SOUNDS, egui::Button::new(egui::RichText::new("Add sound ...").font(f(14.0))))
            .on_hover_text("a sound or song that starts at the play head (.wav; mp3 / ogg / flac too if ffmpeg is installed). Up to 5 per gesture. You can also drop a sound file on the window.").clicked() {
            if let Some(p) = open_dialog("Sound\0*.wav;*.mp3;*.ogg;*.flac;*.m4a;*.aac;*.opus;*.wma\0\0", "Pick a sound to play in the gesture").into_iter().next() {
                self.status = match self.add_sound(&p, fnow) { Ok(s) => (s, false), Err(e) => (e, true) };
            }
        }
        let under = self.sounds.iter().rposition(|s| (s.at as f64) <= tnow && tnow <= s.end()).or(self.sounds.len().checked_sub(1));
        let target = self.snd_sel.filter(|&k| k < self.sounds.len()).or(under);
        if ui4.add_enabled(target.is_some(), egui::Button::new(egui::RichText::new("Start it here").font(f(14.0)))).on_hover_text("move the picked sound (or the one under the play head) so it starts at the play head").clicked() {
            if let Some(i) = target { self.push_undo(); self.sounds[i].at = fnow; }
        }
        if ui4.add_enabled(target.is_some(), egui::Button::new(egui::RichText::new("Remove").font(f(14.0)))).on_hover_text("remove the picked sound (or the one under the play head); Delete key").clicked() {
            if let Some(i) = target { self.push_undo(); self.sounds.remove(i); self.snd_sel = None; }
        }
        if let Some(k) = target {
            ui4.add_space(8.0);
            let nm: String = self.sounds[k].clip.name.chars().take(14).collect();
            ui4.label(egui::RichText::new(format!("{}:", nm)).font(f(13.0)).color(SUB));
            let mut v = self.sounds[k].vol * 100.0;
            ui4.spacing_mut().slider_width = 80.0;
            let r = ui4.add(egui::Slider::new(&mut v, 0.0..=200.0).suffix("%").integer()).on_hover_text("volume of this sound");
            if r.drag_started() || (r.changed() && !r.dragged()) { self.push_undo(); }
            if r.changed() { self.sounds[k].vol = v / 100.0; }
            if ui4.small_button("◀").on_hover_text("start one frame earlier").clicked() { self.push_undo(); self.sounds[k].at = self.sounds[k].at.saturating_sub(2).max(1); }
            if ui4.small_button("▶").on_hover_text("start one frame later").clicked() { self.push_undo(); self.sounds[k].at += 2; }
            ui4.add_space(4.0);
            let inside = tnow > self.sounds[k].at as f64 + 1.0 && tnow < self.sounds[k].end() - 1.0;
            if ui4.add_enabled(inside, egui::Button::new(egui::RichText::new("Trim start").font(f(14.0)))).on_hover_text("cut off this sound before the play head ( [ ); or drag the bar's left edge").clicked() { self.trim_sound(k, true, tnow); }
            if ui4.add_enabled(inside, egui::Button::new(egui::RichText::new("Trim end").font(f(14.0)))).on_hover_text("cut off this sound after the play head ( ] ); or drag the bar's right edge").clicked() { self.trim_sound(k, false, tnow); }
            if ui4.add_enabled(inside && self.sounds.len() < crate::sound::MAX_SOUNDS, egui::Button::new(egui::RichText::new("Split").font(f(14.0)))).on_hover_text("cut it in two at the play head (Ctrl+B)").clicked() { self.split_sound(k, tnow); }
        } else {
            ui4.label(egui::RichText::new("No sounds. The game's own gesture sounds play. Right-click the Sounds lane for more.").font(f(13.0)).color(SUB));
        }

        // trim: mark a start and an end (playback loops there; the zip and the video can use only that part)
        let prow = Rect::from_min_max(pos2(bar.min.x, srow.bottom() + 2.0), pos2(full.max.x, srow.bottom() + 34.0));
        let mut ui5 = ui.new_child(egui::UiBuilder::new().max_rect(prow).layout(egui::Layout::left_to_right(egui::Align::Center)));
        ui5.label(egui::RichText::new("Trim dance").font(fb(14.0)).color(INK));
        ui5.add_space(4.0);
        if ui5.button(egui::RichText::new("Start here").font(f(14.0))).on_hover_text("the dance starts at the play head (I); or drag the blue handle on the ruler").clicked() { self.set_mark(true, tnow); }
        if ui5.button(egui::RichText::new("End here").font(f(14.0))).on_hover_text("the dance ends at the play head (O); or drag the blue handle on the ruler").clicked() { self.set_mark(false, tnow); }
        if ui5.add_enabled(self.mark.is_some(), egui::Button::new(egui::RichText::new("Clear").font(f(14.0)))).on_hover_text("use the whole dance again").clicked() { self.push_undo(); self.mark = None; }
        if ui5.add_enabled(!orig_on && !(self.play_once && self.split_parts().is_some()), egui::Button::new(egui::RichText::new("Find loop").font(f(14.0)))).on_hover_text("look for the longest stretch whose end pose matches its start, so it repeats without a jump (a gesture in parts: moves the Loop part's dividers; else trims the dance to it)").clicked() { self.find_loop(); }
        let ptxt = match self.mark { Some((a, b)) => format!("{} - {}", self.tfmt(a as f64), self.tfmt(b as f64)), None => "whole dance".into() };
        ui5.label(egui::RichText::new(ptxt).font(f(13.0)).color(SUB));
        ui5.add_space(6.0);
        ui5.add_enabled_ui(self.mark.is_some(), |ui| { ui.checkbox(&mut self.zip_marked, egui::RichText::new("Trim the zip too").font(f(14.0))).on_hover_text("the gesture is only the trimmed part (sounds move with it); off = whole dance in the zip, the trim only sets what plays here"); });
        ui5.add_space(6.0);
        if ui5.button(egui::RichText::new("Marker").font(f(14.0))).on_hover_text("put a marker on the ruler at the play head, or take it away (M); Up / Down jump between markers and other edit points").clicked() { self.toggle_marker(); }
        if ui5.add_enabled(self.export.is_none() && self.enc.is_none(), egui::Button::new(egui::RichText::new("Save video ...").font(f(14.0)))).on_hover_text("an .mp4 of the preview (the trimmed part, or the whole dance) with its sounds, in the out folder; needs ffmpeg").clicked() { self.start_export(); }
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

/// m:ss.cc
fn secs_f(game_frames: f64) -> String { let s = (game_frames.max(0.0) / 60.0 * 100.0).round() as u64; format!("{}:{:02}.{:02}", s / 6000, (s / 100) % 60, s % 100) }
/// how much the body moves at each MMD frame (all joints), scaled so a big move is near 255
fn motion_of(poses: &[crate::retarget::HPose]) -> Vec<u8> {
    let mut v: Vec<f64> = vec![0.0; poses.len()];
    for i in 1..poses.len() {
        let (a, b) = (&poses[i - 1], &poses[i]);
        v[i] = a.wp.iter().zip(&b.wp).map(|(p, q)| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()).sum();
    }
    if v.len() > 1 { v[0] = v[1]; }
    let mut s = v.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let top = s.get(s.len() * 98 / 100).copied().unwrap_or(1.0).max(1e-6);
    v.iter().map(|x| (x / top * 230.0).min(255.0) as u8).collect()
}

/// a face list with a search box (by number or name); returns the face clicked
fn face_picker(ui: &mut egui::Ui, filter: &mut String, ids: &[u32], cur: u32, hover: &mut Option<u32>) -> Option<u32> {
    let te = ui.add(egui::TextEdit::singleline(filter).hint_text("search faces (number or name)").desired_width(240.0));
    if !te.has_focus() && filter.is_empty() { te.request_focus(); }
    let q = filter.trim().to_lowercase();
    let mut pick = None;
    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
        for &id in ids {
            let l = face_label(id);
            if !q.is_empty() && !l.to_lowercase().contains(&q) { continue; }
            let r = ui.selectable_label(id == cur, egui::RichText::new(l).font(f(13.0)));
            if r.hovered() { *hover = Some(id); }
            if r.clicked() { pick = Some(id); }
        }
    });
    if pick.is_none() && te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        pick = ids.iter().copied().find(|&id| q.is_empty() || face_label(id).to_lowercase().contains(&q));
    }
    pick
}

/// list rows: a gesture in parts ("Name - start", "Name - loop", "Name - end", next to each other) becomes one group
/// ((index, slot), Some((name, [(part, slot)]))); any other row stays alone ((index, slot), None)
fn group_parts(list: &[usize], name: impl Fn(usize) -> String) -> Vec<((usize, usize), Option<(String, Vec<(String, usize)>)>)> {
    // "Name - part" -> (Name, Part)
    let split = |nm: &str| -> Option<(String, String)> {
        let (b, p) = nm.rsplit_once(" - ")?;
        let p = p.trim(); if b.trim().is_empty() || p.is_empty() { return None; }
        let mut c = p.chars(); let p = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
        Some((b.trim().to_string(), p))
    };
    let mut out = vec![];
    let mut i = 0;
    while i < list.len() {
        if let Some((base, part)) = split(&name(list[i])) {
            let mut parts = vec![(part, list[i])];
            let mut j = i + 1;
            while j < list.len() {
                match split(&name(list[j])) { Some((b2, p2)) if b2 == base => { parts.push((p2, list[j])); j += 1; } _ => break }
            }
            if parts.len() > 1 { out.push(((i, list[i]), Some((base, parts)))); i = j; continue; }
        }
        out.push(((i, list[i]), None));
        i += 1;
    }
    out
}

fn tick_label(sec: f64) -> String { let w = sec.floor() as u64; if (sec - w as f64).abs() > 0.01 { format!("{}:{:02}.5", w / 60, w % 60) } else { format!("{}:{:02}", w / 60, w % 60) } }
/// faces of the part from game frame a to b, moved to start at 0
fn shift_faces(ev: &[(u32, u32)], a: u32, b: u32) -> Vec<(u32, u32)> {
    let mut out = vec![(0, crate::faces::id_at(ev, a as f64).0)];
    for &(f, id) in ev { if f > a && f <= b { out.push((f - a, id)); } }
    out.dedup_by(|y, x| x.1 == y.1);
    out
}
/// the dance with left and right swapped: bone names (左 <-> 右), sideways moves and turns mirrored, winks swapped
fn mirror_vmd(v: &vmd::Vmd) -> vmd::Vmd {
    let sw = |n: &str| -> String { n.chars().map(|c| match c { '左' => '右', '右' => '左', x => x }).collect() };
    let wink = |n: &str| -> String { match n { "ウィンク" => "ウィンク右".into(), "ウィンク右" => "ウィンク".into(), "ウィンク２" => "ｳｨﾝｸ２右".into(), "ｳｨﾝｸ２右" => "ウィンク２".into(), x => x.to_string() } };
    let mut o = v.clone();
    o.bones = v.bones.iter().map(|(n, ks)| (sw(n), ks.iter().map(|k| { let mut k = k.clone(); k.pos = [-k.pos[0], k.pos[1], k.pos[2]]; k.rot = crate::math::Q::new(k.rot.x, -k.rot.y, -k.rot.z, k.rot.w); k }).collect())).collect();
    o.morphs = v.morphs.iter().map(|(n, ks)| (wink(n), ks.clone())).collect();
    o.ik = v.ik.iter().map(|(f, l)| (*f, l.iter().map(|(n, b)| (sw(n), *b)).collect())).collect();
    o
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
        self.ensure_sec();
        self.keys(ctx);
        // saving a video: show its next frame
        if let Some(ex) = &self.export { if ex.i < ex.frames.len() { self.t = ex.frames[ex.i]; self.playing = false; self.show_orig = false; } }
        // a video being encoded
        if self.enc.as_ref().map(|h| h.is_finished()).unwrap_or(false) {
            let r = self.enc.take().unwrap().join().unwrap_or_else(|_| Err("the video encoder stopped".into()));
            self.status = match r { Ok(s) => (s, false), Err(e) => (e, true) };
        }
        if self.enc.is_some() { ctx.request_repaint_after(std::time::Duration::from_millis(200)); }
        // hear the sounds: while your dance plays, the dance follows the sound clock; a jump, pause or sound change restarts it
        let (lo, hi) = self.play_range();
        if self.playing && !self.showing_orig() && self.conv.is_some() && (self.t < lo || self.t > hi) { self.t = lo; }
        let hear = !self.audio_off && self.playing && self.speed == 1.0 && self.export.is_none() && !self.showing_orig() && !self.sounds.is_empty() && self.conv.is_some();
        if hear {
            let frames = hi;
            let sig = self.sounds.iter().fold(1469598103934665603u64, |h, s| [s.at as u64, s.clip.pcm.len() as u64, s.vol.to_bits() as u64, s.cut0.to_bits(), s.len.to_bits(), s.fi.to_bits(), s.fo.to_bits(), s.mute as u64].iter().fold(h, |h, v| (h ^ v).wrapping_mul(1099511628211))) ^ (lo as u64);
            let restart = match &self.audio { None => true, Some((_, _, _, last, s)) => (self.t - last).abs() > 0.5 || *s != sig };
            if restart {
                self.audio = None;
                let t0 = self.t.min(frames);
                let ml = self.mix_list();
                let mixin: Vec<(&crate::sound::Clip, u32, f32)> = ml.iter().map(|s| (&s.0, s.1, s.2)).collect();
                if t0 < frames - 1.0 { match crate::sound::Out::play(crate::sound::mix(&mixin, t0, frames)) { Some(o) => self.audio = Some((o, t0, std::time::Instant::now(), t0, sig)), None => { self.audio_off = true; self.status = ("Can't play sounds here (no sound output found). The zip still gets them.".into(), true); } } }
            } else if let Some(a) = &mut self.audio {
                let nt = a.1 + a.2.elapsed().as_secs_f64() * 60.0;
                self.t = if nt > frames { if self.repeat { lo } else { self.playing = false; hi } } else { nt };
                a.3 = if nt > frames { -1.0 } else { self.t };
            }
            if self.audio.is_some() { ctx.request_repaint(); }
        } else { self.audio = None; }
        if self.playing && !(hear && self.audio.is_some()) {
            let dt = ctx.input(|i| i.stable_dt).min(0.1) as f64 * 60.0 * self.speed;
            let rep = self.repeat;
            let wrap = |t: &mut f64, playing: &mut bool, lo: f64, hi: f64| {
                if *t > hi { if rep { *t = lo; } else { *t = hi; *playing = false; } }
                else if *t < lo { if rep { *t = hi; } else { *t = lo; *playing = false; } }
            };
            if self.showing_orig() { if let Some(n) = self.orig.as_ref().map(|x| x.2.frames as f64) { self.ot += dt; wrap(&mut self.ot, &mut self.playing, 0.0, n); ctx.request_repaint(); } }
            else if self.conv.is_some() { self.t += dt; wrap(&mut self.t, &mut self.playing, lo, hi); ctx.request_repaint(); }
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
        self.export_step(ctx);
        // picture for review (--shot)
        if let (Some((file, frames, asked)), false) = (self.shot.clone(), self.export.is_some() || self.enc.is_some()) {
            if self.cli_fl && frames == 3 { self.cli_fl = false; let t0 = std::time::Instant::now(); self.find_loop(); eprintln!("{} ({:?})", self.status.0, t0.elapsed()); }
            if self.shot_zip && frames == 5 { for s in std::mem::take(&mut self.cli_list) { self.slot = s; self.loop_on = self.default_loop(); self.queue_add(); } self.make_zip(); }
            if !asked && frames > 15 && self.export.is_none() { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot); self.shot = Some((file.clone(), frames + 1, true)); } else { self.shot = Some((file.clone(), frames + 1, asked)); }
            for e in ctx.input(|i| i.raw.events.clone()) {
                if let (egui::Event::Screenshot { image, .. }, true) = (e, asked) {
                    if let Some(im) = image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, image.as_raw().to_vec()) { let _ = im.save(&file); }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            ctx.request_repaint();
        }
    }
}

impl App {
    /// keys (when no text box has the keyboard): Space play/pause, Left/Right one frame (Shift: one second), Home/End,
    /// I/O mark the part, Ctrl+Z / Ctrl+Y undo/redo, Delete removes the picked sound, Esc stops a video being saved
    /// cut a sound off before (`front`) or after the play head
    fn trim_sound(&mut self, k: usize, front: bool, t: f64) {
        if k >= self.sounds.len() { return; }
        self.push_undo();
        let s = &self.sounds[k];
        self.sounds[k] = if front { s.trim(t, s.end()) } else { s.trim(s.at as f64, t) };
    }
    fn keys(&mut self, ctx: &egui::Context) {
        use egui::Key;
        if ctx.input(|i| i.key_pressed(Key::Escape)) && self.export.is_some() { self.export = None; self.status = ("Video stopped.".into(), false); return; }
        if ctx.wants_keyboard_input() || self.export.is_some() { return; }
        let (m, pr) = ctx.input(|i| (i.modifiers, [Key::Space, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End, Key::I, Key::O, Key::Z, Key::Y, Key::Delete, Key::OpenBracket, Key::CloseBracket].map(|k| i.key_pressed(k))));
        if pr[0] { self.playing = !self.playing; }
        let big = if m.shift { 60.0 } else { 2.0 };
        if pr[1] { self.step(-big); }
        if pr[2] { self.step(big); }
        let (lo, hi) = if self.showing_orig() { (0.0, self.orig.as_ref().map(|x| x.2.frames as f64).unwrap_or(0.0)) } else { self.play_range() };
        if pr[3] { if self.showing_orig() { self.ot = lo; } else { self.t = lo; } self.playing = false; }
        if pr[4] { if self.showing_orig() { self.ot = hi; } else { self.t = hi; } self.playing = false; }
        if !self.showing_orig() {
            if pr[5] && !m.command { self.set_mark(true, self.t); }
            if pr[6] && !m.command { self.set_mark(false, self.t); }
            if pr[7] && m.command { if m.shift { self.redo(); } else { self.undo(); } }
            if pr[8] && m.command { self.redo(); }
            if pr[10] || pr[11] {
                let t = self.t;
                let under = self.sounds.iter().rposition(|s| (s.at as f64) < t && t < s.end());
                if let Some(k) = self.snd_sel.filter(|&k| k < self.sounds.len() && (self.sounds[k].at as f64) < t && t < self.sounds[k].end()).or(under) { self.trim_sound(k, pr[10], t); }
            }
            if pr[9] { if let Some(k) = self.snd_sel.filter(|&k| k < self.sounds.len()) { self.push_undo(); self.sounds.remove(k); self.snd_sel = None; } }
            if ctx.input(|i| i.key_pressed(Key::M)) && !m.command { self.toggle_marker(); }
            if ctx.input(|i| i.key_pressed(Key::B)) && m.command {
                let t = self.t;
                let k = self.snd_sel.filter(|&k| k < self.sounds.len() && (self.sounds[k].at as f64) < t && t < self.sounds[k].end()).or_else(|| self.sounds.iter().rposition(|s| (s.at as f64) < t && t < s.end()));
                if let Some(k) = k { self.split_sound(k, t); }
            }
        }
        let (kj, kk, kl, ku, kd, ks, kb) = ctx.input(|i| [Key::J, Key::K, Key::L, Key::ArrowUp, Key::ArrowDown, Key::S, Key::Backslash].map(|k| i.key_pressed(k))).into();
        if kk { self.playing = false; }
        if kj { self.speed = if self.playing && self.speed < 0.0 { (self.speed * 2.0).max(-4.0) } else { -1.0 }; self.playing = true; }
        if kl { self.speed = if self.playing && self.speed > 0.0 { (self.speed * 2.0).min(4.0) } else { 1.0 }; self.playing = true; }
        if ku || kd {
            let pts = self.edit_points();
            let t = if self.showing_orig() { self.ot } else { self.t };
            let to = if ku { pts.iter().rev().find(|p| **p < t - 0.5).copied() } else { pts.iter().find(|p| **p > t + 0.5).copied() };
            if let Some(p) = to { if self.showing_orig() { self.ot = p; } else { self.t = p; } self.playing = false; }
        }
        if ks && !m.command { self.snap_on = !self.snap_on; self.status = (if self.snap_on { "Snap on." } else { "Snap off." }.into(), false); }
        if kb { self.tl_zoom = 1.0; }
    }

    /// times worth jumping or snapping to: start, end, trim, markers, face changes, sound edges
    fn edit_points(&self) -> Vec<f64> {
        let n = if self.showing_orig() { self.orig.as_ref().map(|x| x.2.frames).unwrap_or(0) } else { self.conv.as_ref().map(|c| c.frames).unwrap_or(0) };
        let mut v: Vec<f64> = vec![0.0, n as f64];
        v.extend(self.markers.iter().map(|x| *x as f64));
        if !self.showing_orig() {
            if let Some((a, b)) = self.mark { v.push(a as f64); v.push(b as f64); }
            if let Some(c) = &self.conv { v.extend(c.faces.iter().filter(|x| x.0 > 0).map(|x| x.0 as f64)); }
            for s in &self.sounds { v.push(s.at as f64); v.push(s.end()); }
        } else if let Some(o) = &self.orig { v.extend(o.2.faces.iter().filter(|x| x.0 > 0).map(|x| x.0 as f64)); }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        v
    }
    fn toggle_marker(&mut self) {
        if self.conv.is_none() { return; }
        let f = ((self.t / 2.0).round() * 2.0) as u32;
        self.push_undo();
        match self.markers.iter().position(|m| m.abs_diff(f) <= 2) { Some(i) => { self.markers.remove(i); } None => { let i = self.markers.partition_point(|m| *m < f); self.markers.insert(i, f); } }
    }
    fn split_sound(&mut self, k: usize, t: f64) {
        if k >= self.sounds.len() || self.sounds.len() >= crate::sound::MAX_SOUNDS { return; }
        let s = self.sounds[k].clone();
        if t <= s.at as f64 + 1.0 || t >= s.end() - 1.0 { return; }
        self.push_undo();
        let mut l = s.trim(s.at as f64, t); l.fo = 0.0;
        let mut r = s.trim(t, s.end()); r.fi = 0.0;
        self.sounds[k] = l; self.sounds.insert(k + 1, r); self.snd_sel = Some(k + 1);
        self.status = ("Sound split in two.".into(), false);
    }
    fn set_face_at(&mut self, fr: u32, id: u32) {
        let Some(c) = &self.conv else { return };
        let mut ev = c.faces.clone();
        self.push_undo();
        if ev.is_empty() { ev.push((0, 125)); }
        match ev.iter().position(|x| x.0 == fr) { Some(i) => ev[i].1 = id, None => { let i = ev.partition_point(|x| x.0 < fr); ev.insert(i, (fr, id)); } }
        ev.dedup_by(|b, a| a.1 == b.1);
        if let Some(c) = &mut self.conv { c.set_faces(ev); }
        self.face_edited = true;
    }
    fn remove_face_change(&mut self, i: usize) {
        let Some(c) = &self.conv else { return };
        if i == 0 || i >= c.faces.len() { return; }
        let mut ev = c.faces.clone();
        self.push_undo();
        ev.remove(i); ev.dedup_by(|b, a| a.1 == b.1);
        if let Some(c) = &mut self.conv { c.set_faces(ev); }
        self.face_edited = true;
    }
    /// time as the timeline shows it (seconds or MMD frames)
    fn tfmt(&self, fr: f64) -> String { if self.tc_frames { format!("{}", (fr / 2.0).round() as u32) } else { secs_f(fr) } }
    fn mix_list(&self) -> Vec<(crate::sound::Clip, u32, f32)> { self.sounds.iter().filter(|s| !s.mute).map(|s| (s.used(), s.at, s.vol)).collect() }
    /// a drag on the timeline: follows the mouse (sticking to edit points when Snap is on) until the button is let go
    fn drag_update(&mut self, ui: &egui::Ui, fr_at: &dyn Fn(f32) -> f64, ev: &[(u32, u32)], frames: u32, tnow: f64, fpp: f64) {
        let Some(d) = self.drag else { return };
        let snd_k = match d { Drag::Snd(k, _) | Drag::SndL(k) | Drag::SndR(k) | Drag::FadeIn(k) | Drag::FadeOut(k) => Some(k), _ => None };
        if snd_k.map(|k| k >= self.sounds.len()).unwrap_or(false) { self.drag = None; return; }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.drag = None;
            let msg = match (d, snd_k) {
                (_, Some(k)) => { let s = &self.sounds[k]; format!("Sound \"{}\": {} - {}{}.", s.clip.name, self.tfmt(s.at as f64), self.tfmt(s.end()), if s.fi > 0.0 || s.fo > 0.0 { format!(", fades {:.1} s / {:.1} s", s.fi, s.fo) } else { String::new() }) }
                (Drag::Mark(_), _) => self.mark.map(|(a, b)| format!("Dance trimmed to {} - {}.", self.tfmt(a as f64), self.tfmt(b as f64))).unwrap_or_default(),
                (Drag::Face(_), _) => "Face change moved.".into(),
                (Drag::Sec(_), _) => { let b = self.sec_bounds(); self.split_parts().map(|p| p.iter().enumerate().map(|(i, p)| format!("{} {} - {}", p.0, self.tfmt(b[i] as f64), self.tfmt(b[i + 1] as f64))).collect::<Vec<_>>().join(", ") + ".").unwrap_or_default() }
                _ => String::new(),
            };
            if !msg.is_empty() { self.status = (msg, false); }
            return;
        }
        let Some(pt) = ui.ctx().pointer_interact_pos() else { return };
        let fr = fr_at(pt.x);
        // snap points, without the edges of what is being dragged
        let mut pts: Vec<f64> = vec![];
        if self.snap_on {
            pts = self.edit_points(); pts.push(tnow);
            let own: Vec<f64> = match d {
                Drag::Face(i) => vec![ev[i].0 as f64],
                Drag::Mark(_) => self.mark.map(|(a, b)| vec![a as f64, b as f64]).unwrap_or_default(),
                Drag::Sec(k) => self.sec.get(k).map(|x| vec![*x as f64]).unwrap_or_default(),
                _ => snd_k.map(|k| vec![self.sounds[k].at as f64, self.sounds[k].end()]).unwrap_or_default(),
            };
            pts.retain(|p| !own.iter().any(|o| (o - p).abs() < 0.5));
        }
        let thr = 8.0 * fpp;
        let sn = |x: f64| -> (f64, f64) { pts.iter().map(|p| (*p, (p - x).abs())).filter(|q| q.1 < thr).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap_or((x, f64::MAX)) };
        match d {
            Drag::Snd(k, off) => {
                let len = self.sounds[k].len * 60.0;
                let a = fr - off;
                let ((a1, d1), (b1, d2)) = (sn(a), sn(a + len));
                let a = if d2 < d1 { b1 - len } else { a1 };
                self.sounds[k].at = a.round().max(1.0) as u32;
            }
            Drag::SndL(k) => { let s = &self.sounds[k]; let n = s.trim(sn(fr).0, s.end()); self.sounds[k] = n; }
            Drag::SndR(k) => { let s = &self.sounds[k]; let n = s.trim(s.at as f64, sn(fr).0); self.sounds[k] = n; }
            Drag::FadeIn(k) => { let s = &mut self.sounds[k]; s.fi = ((fr - s.at as f64) / 60.0).clamp(0.0, (s.len - s.fo).max(0.0)); }
            Drag::FadeOut(k) => { let s = &mut self.sounds[k]; s.fo = ((s.end() - fr) / 60.0).clamp(0.0, (s.len - s.fi).max(0.0)); }
            Drag::Face(i) => {
                if i == 0 || i >= ev.len() { self.drag = None; return; }
                let lo = ev[i - 1].0 + 2;
                let hi = ev.get(i + 1).map(|e| e.0.saturating_sub(2)).unwrap_or(frames.saturating_sub(2)).max(lo);
                let f = (((sn(fr).0 / 2.0).round() * 2.0) as u32).clamp(lo, hi);
                let mut e = ev.to_vec(); e[i].0 = f;
                if let Some(c) = &mut self.conv { c.set_faces(e); }
                self.face_edited = true;
            }
            Drag::Sec(k) => {
                if k >= self.sec.len() { self.drag = None; return; }
                let (ra, re) = self.split_range(); let _ = frames;
                let lo = if k == 0 { ra + 2 } else { self.sec[k - 1] + 2 };
                let hi = self.sec.get(k + 1).map(|x| x.saturating_sub(2)).unwrap_or(re.saturating_sub(2)).max(lo);
                self.sec[k] = (((sn(fr).0 / 2.0).round() * 2.0) as u32).clamp(lo, hi);
            }
            Drag::Mark(start) => {
                if let Some((a, b)) = self.mark {
                    let f = ((sn(fr).0 / 2.0).round() * 2.0) as u32;
                    self.mark = Some(if start { (f.min(b.saturating_sub(2)), b) } else { (a, f.max(a + 2).min(frames)) });
                }
            }
        }
        self.playing = false;
    }

    /// video: grab one picture of the preview per frame, then encode with ffmpeg in the background
    fn export_step(&mut self, ctx: &egui::Context) {
        let Some(ex) = &mut self.export else { return };
        ctx.request_repaint();
        let mut got = false;
        for e in ctx.input(|i| i.raw.events.clone()) {
            if let egui::Event::Screenshot { image, .. } = e {
                if !ex.asked { continue; }
                let ppp = ctx.pixels_per_point();
                let r = self.view_rect;
                let (x0, y0) = ((r.left() * ppp).max(0.0) as u32, (r.top() * ppp).max(0.0) as u32);
                let (w, h) = (((r.width() * ppp) as u32).min(image.size[0] as u32 - x0) & !1, ((r.height() * ppp) as u32).min(image.size[1] as u32 - y0) & !1);
                if let Some(im) = image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, image.as_raw().to_vec()) {
                    let crop = image::imageops::crop_imm(&im, x0, y0, w, h).to_image();
                    let _ = crop.save(ex.dir.join(format!("f{:05}.png", ex.i)));
                }
                got = true;
            }
        }
        if got { ex.i += 1; ex.asked = false; ex.shown = 0; }
        if ex.i >= ex.frames.len() {
            let ex = self.export.take().unwrap();
            let ml = self.mix_list();
            let mixin: Vec<(&crate::sound::Clip, u32, f32)> = ml.iter().map(|s| (&s.0, s.1, s.2)).collect();
            let wav = if mixin.is_empty() { None } else { let w = ex.dir.join("sound.wav"); crate::sound::write_wav(&w, &crate::sound::mix(&mixin, ex.from, ex.to)).ok().map(|_| w) };
            let n = ex.frames.len();
            self.status = (format!("Encoding the video ({} pictures) ...", n), false);
            self.enc = Some(std::thread::spawn(move || encode_video(&ex.dir, wav.as_deref(), &ex.out)));
            return;
        }
        if !ex.asked {
            // the new frame has been drawn once: take its picture
            if ex.shown >= 1 { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot); ex.asked = true; } else { ex.shown += 1; }
        }
        self.status = (format!("Saving the video: picture {} of {} (Esc stops)", ex.i + 1, ex.frames.len()), false);
    }
}

/// pictures f00000.png ... (30 a second) and an optional sound -> .mp4 with ffmpeg; the pictures are removed when it worked
fn encode_video(dir: &Path, wav: Option<&Path>, out: &Path) -> Result<String, String> {
    if let Some(p) = out.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())?; }
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args(["-y", "-v", "error", "-framerate", "30", "-i"]).arg(dir.join("f%05d.png"));
    if let Some(w) = wav { cmd.arg("-i").arg(w); }
    cmd.args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20"]);
    if wav.is_some() { cmd.args(["-c:a", "aac", "-b:a", "192k", "-shortest"]); }
    cmd.arg(out);
    #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
    match cmd.output() {
        Err(_) => Err(format!("ffmpeg is not installed, so no .mp4 was made; the pictures are in {}", dir.display())),
        Ok(o) if !o.status.success() => Err(format!("ffmpeg could not make the video: {}", String::from_utf8_lossy(&o.stderr).trim())),
        Ok(_) => { let _ = std::fs::remove_dir_all(dir); Ok(format!("Saved the video {}.", out.file_name().unwrap_or_default().to_string_lossy())) }
    }
}

pub fn set_time(app: &mut App, t: f64) { app.t = t; app.ot = t; app.playing = false; }
pub fn set_yaw(app: &mut App, y: f32) { app.yaw = y; }
pub fn set_closeup(app: &mut App) { app.closeup = true; }
pub fn set_zoom(app: &mut App, z: f32) { app.zoom = z.clamp(0.3, 12.0); }
pub fn trim_sound_cli(app: &mut App, a: f64, b: f64) { if let Some(s) = app.sounds.last() { let n = s.trim(a * 60.0, b * 60.0); *app.sounds.last_mut().unwrap() = n; } }
pub fn fade_sound_cli(app: &mut App, fi: f64, fo: f64) { if let Some(s) = app.sounds.last_mut() { s.fi = fi; s.fo = fo; } }
pub fn markers_cli(app: &mut App, m: &[f64], frames: bool) { app.markers = m.iter().map(|x| ((x * 30.0).round() * 2.0) as u32).collect(); app.tc_frames = frames; }
pub fn add_sound_cli(app: &mut App, p: &std::path::Path, frame: u32) { match crate::sound::load(p) { Ok(c) => app.sounds.push(Snd::new(c, frame.max(1))), Err(e) => eprintln!("sound: {}", e) } }
pub fn set_flags_cli(app: &mut App, mirror: bool, ghosts: bool, follow: bool, mark: Option<(u32, u32)>, tl_zoom: Option<f64>) {
    app.mirror = mirror; if mirror { app.dirty = true; app.reconvert(); }
    app.ghosts = ghosts; app.follow = follow; app.mark = mark;
    if let Some(z) = tl_zoom { app.tl_zoom = z.max(1.0); }
}
pub fn play_once_cli(app: &mut App) { app.play_once = true; }
pub fn find_loop_cli(app: &mut App) { app.cli_fl = true; }
pub fn list_cli(app: &mut App, slots: Vec<usize>) { app.cli_list = slots; }
pub fn start_export_cli(app: &mut App) { app.start_export(); }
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
