# Built-in data (not in the repo)

Game files are no longer built in: the app copies them from the player's own unpacked chunk on the first start
(`src/gamedata.rs`, cached in `%APPDATA%\MotionConverter\gamedata`).

One file is still built in:

| File | From |
|---|---|
| `gigi_skeleton.pmx` | made by `--make-builtin <model.pmx>` (developer build) from an MMD model with standard bone names; only the bones are kept |

First build: create an empty `gigi_skeleton.pmx`, build with `--features dev`, run `MotionConverter.exe --make-builtin <model.pmx>` from the `rust` folder, then build again.
