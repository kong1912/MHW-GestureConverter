# Built-in data (not in the repo)

The exe embeds five files that come from the game or from an MMD model, so they are not committed:

| File | From |
|---|---|
| `vanilla_co00_06.lmt` | game file `hm/common/mot/co00_06/co00_06.lmt` (unpacked chunks): gestures |
| `vanilla_co00_03.lmt` | game file `hm/common/mot/co00_03/co00_03.lmt`: most gestures, still poses |
| `vanilla_co00_07.lmt` | game file `hm/common/mot/co00_07/co00_07.lmt`: guild card poses |
| `hunter_skeleton.bin` | made by `--make-builtin` from the hunter body model `pl/f_equip/pl119_0000/body/mod/f_body119_0000.mod3` |
| `gigi_skeleton.pmx` | made by `--make-builtin` from an MMD model `.pmx` with standard bone names (bones only are kept) |

First build: create the five files empty, build, then run

    MotionConverter.exe --make-builtin <model.pmx> <f_body119_0000.mod3>

from the `rust` folder (writes the two skeleton files), copy `co00_03.lmt`, `co00_06.lmt` and `co00_07.lmt` in as `vanilla_co00_03.lmt`, `vanilla_co00_06.lmt` and `vanilla_co00_07.lmt`, and build again.

The built-in preview models: the Admiral (male) and the Handler (female, `npc/npc026/mod/npc026*.mod3` as `handler.mod3`, `handler_face.mod3`, `handler_hair.mod3`). For the Admiral copy the game's `npc/npc019/mod/npc019.mod3`, `npc019_face.mod3` and `npc019_hair.mod3` in as `admiral.mod3`, `admiral_face.mod3` and `admiral_hair.mod3`.

Face expressions: the game's own `pl/common/face_mot/pl_face.lmt` (from the chunk, not a face mod) copied in as `pl_face.lmt`.
