# MHW Gesture Converter

Turns an MMD dance (`.vmd`) into a Monster Hunter: World (Iceborne) hunter gesture. One Windows exe, no Blender.

- Drop a `.vmd` (and its face `.vmd`, if separate) on the window; a hunter stick figure previews the dance.
- Pick the gesture slot to replace (co00_06 entries 260-283), on top of the game's original gestures or of an existing dance-pack zip (its other dances are kept).
- **Make mod zip** writes `nativePC/hm/common/mot/co00_06/co00_06.lmt` into a zip in the `out` folder.

## How it works
MMD keys are posed on an MMD skeleton (bezier interpolation, inherited rotation, MMD-style CCD IK for legs and toes), the arms are levelled from A-pose to the hunter's T-pose, each hunter bone copies its MMD bone's world rotation change, the hip height is scaled to the hunter (105 cm), 30 fps becomes 60 fps, and face morph keys become game face expressions on the face channel (bone 251). The game's IK helper bones (247-254) are filled the way vanilla gestures carry them. The new entry is appended to the file and only its offset is changed, so every other gesture stays byte-identical.

## Build
Rust (stable, GNU or MSVC), `cd rust && cargo build --release`. The embedded game/model data is not in the repo: see `rust/src/data/README.md`.

Command-line checks: `--vmd-info`, `--pmx-info`, `--skel`, `--dump-lmt <lmt> <entry>`, `--roundtrip`, `--check <vmd> <pmx> <mod3> <lmt> <entry> <offset>` (compare with an existing gesture), `--convert`.

## Credits
- Bone map and gesture-file (LMT) format knowledge: [Free Kinetics](https://github.com/AsteriskAmpersand) by AsteriskAmpersand, shared by Dimcirui.
- Monster Hunter: World is by Capcom. No game files are included here.
- Dances you convert belong to their makers; follow each dance's readme.
