# MHW Gesture Converter

Turns an MMD dance (`.vmd`) or pose (`.vpd`) into a Monster Hunter: World (Iceborne) hunter gesture. One Windows exe, no Blender.

**You need your own copy of the game.** The app builds on the game's motion files and ships none of them. On the first start it asks for your unpacked chunk folder (made with [WorldChunkTool](https://github.com/mhvuze/WorldChunkTool)) and copies the 32 files it needs (about 50 MB) to `%APPDATA%\MotionConverter\gamedata`; after that the chunk can be deleted. Same from the command line: `MotionConverter --chunk <folder>`.

- Drop a `.vmd` (and its face `.vmd`, if separate) on the window; a hunter stick figure previews the dance (drag to turn, mouse wheel to zoom, right-drag to move, double-click to reset).
- Click any row to watch the game's own animation for it on the same stick figure ("Game's original"); switch back with "Your dance".
- **Show: Male (Admiral)** (default) or **Female (Handler)** poses the game's NPC model; **Character** poses a character armour mod (any zip with hunter `.mod3` files, or drop the zip, an unzipped mod folder or a single `.mod3` on the window; textures are found from the folder's `nativePC` root) instead of the stick figure. **Characters ...** lists the character armour zips found in the Mod Manager's `ModManagerData/ModsCache` (every Steam library) and in the last picked zip's folder (only the zip directory is read). Drawn with the colour textures (when the zip has them) and smooth shading; hair and cloth physics are not simulated.
- **Sounds**: **Add sound** puts a sound or song in the gesture at the play head (.wav, or anything ffmpeg reads); Play on "Your dance" plays them in sync (Windows waveOut). The tool encodes Wwise ADPCM itself and writes its own bank `pl_gesture_snd.nbnk`, adds it to `sound/pl/pl_prop_cmn_snd_bk.wwbk`, adds one event-list record per sound to `pl_prop_cmn_snd_ev.wwev` (ReqNo 10000 + (file*1000 + entry)*5 + k) and gives the gesture its own timeline whose `EventLoop` type holds them (ReqNo / ReleaseTime in slots E, G, H, D, C, `mFlag` bit on from start to end), so the game stops them when the gesture ends or is cancelled.
- **Faces**: the strip under the play bar shows the face expressions over time (the game's own 135 faces, by id). Pick **Face here** to change the face from the play head on, **Remove this change**, or **Automatic faces** to go back; **Face rules** sets which game face each MMD face key becomes. The Admiral / Handler / character preview shows the face, **Face close-up** zooms in.
- Pick what to replace, in two lists of whole-body entries (gestures only): **Gestures** = `co00_03` entries 350-496 that have a known name (125 rows: start / loop / end parts; unnamed entries are left out), **Poses** = `co00_06` 260-283 (the 24 photo-mode poses: Cutesy, Cutesy (Reversed), Powerful, Crouching, Unique). Work on top of the game's originals or of an existing pack zip (its other entries and files are kept).
- Names: `co00_03` 350-480 from 时一's character-motion LMT table (caimogu), 481-496 from the "MHW Gestures 2" extraction list; the rest come from the finder pack.
- A still pose (the frame shown, or a `.vpd`) is written as a held, looping entry; otherwise the whole motion, looping or one-shot as the game's own entry was.
- **Make mod zip** writes `nativePC/hm/common/mot/co00_03/co00_03.lmt` or `.../co00_06/co00_06.lmt` into a zip in the `out` folder.
- `--finder out.zip` (developer build) builds a pack where every gesture shows its row number in game (arms up = tens, claps = ones), to find which row is which.
- Settings (`work/`) and made zips (`out/`) go next to the exe when that folder is writable, else to `%APPDATA%\MotionConverter`.

## How it works
MMD keys are posed on an MMD skeleton (bezier interpolation, inherited rotation, MMD-style CCD IK for legs and toes), the arms are levelled from A-pose to the hunter's T-pose, each hunter bone copies its MMD bone's world rotation change, the hip height is scaled to the hunter (105 cm), 30 fps becomes 60 fps, and face morph keys become game face expressions on the face channel (bone 251). The game's IK helper bones (247-254) are filled the way vanilla gestures carry them. The new entry is appended to the file and only its offset is changed, so every other gesture stays byte-identical.

## Build
Windows only. Rust (stable, GNU or MSVC), `cd rust && cargo build --release`. One file is built in and not in the repo yet: `rust/src/data/gigi_skeleton.pmx`, the reference MMD skeleton (see `rust/src/data/README.md`). Game files are read at run time, never built in.

Developer commands (format dumps and checks) need `cargo build --release --features dev`: `--vmd-info`, `--pmx-info`, `--skel`, `--dump-lmt <lmt> <entry>`, `--roundtrip`, `--check <vmd> <pmx> <mod3> <lmt> <entry> <offset>` (compare with an existing gesture), `--convert`, `--finder`.

## Credits
- Bone map and gesture-file (LMT) format knowledge: [Free Kinetics](https://github.com/AsteriskAmpersand) by AsteriskAmpersand, shared by Dimcirui.
- LMT loader rules (key streams end on the last frame, shared track-table flags, translation basis w = 1): [MHW Anim Tools](https://github.com/wowo-dot/mhw-anim-tools) docs (MIT). No code copied.
- Monster Hunter: World is by Capcom. No game files are included here.
- Dances you convert belong to their makers; follow each dance's readme.
