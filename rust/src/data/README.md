# Built-in data (not in the repo)

The exe embeds five files that come from the game or from an MMD model, so they are not committed:

| File | From |
|---|---|
| `vanilla_co00_06.lmt` | game file `hm/common/mot/co00_06/co00_06.lmt` (unpacked chunks): gestures |
| `vanilla_co00_03.lmt` | game file `hm/common/mot/co00_03/co00_03.lmt`: most gestures, still poses |
| `vanilla_co00_07.lmt` | game file `hm/common/mot/co00_07/co00_07.lmt`: guild card poses |
| `hunter_skeleton.bin` | made by `--make-builtin` from the hunter body model `pl/f_equip/pl119_0000/body/mod/f_body119_0000.mod3` |
| `gigi_skeleton.pmx` | made by `--make-builtin` from an MMD model `.pmx` with standard bone names (bones only are kept) |

First build: create the files empty, build with `--features dev`, then run

    MotionConverter.exe --make-builtin <model.pmx> <f_body119_0000.mod3>

from the `rust` folder (writes the two skeleton files), copy `co00_03.lmt`, `co00_06.lmt` and `co00_07.lmt` in as `vanilla_co00_03.lmt`, `vanilla_co00_06.lmt` and `vanilla_co00_07.lmt`, and build again.

The built-in preview models (Admiral = male, Handler = female, with their colour textures): `MotionConverter --npc-pack <unpacked chunk folder> npc019 src/data/admiral.zip` and `... npc026 src/data/handler.zip`.

Face expressions: the game's own `pl/common/face_mot/pl_face.lmt` (from the chunk, not a face mod) copied in as `pl_face.lmt`.

- `palico.zip`: the game's `otomo/ot000/mod/otomo000/` `otomo000.mod3`, `otomo000.mrl3` and its `*_BML.tex` colour textures (same paths), for the palico in the preview.
- `vanilla_otomo_05.lmt`: the game's `otomo/common/mot/otomo_05/otomo_05.lmt` (palico gesture answers), for "Palico dances too".
- `pl_prop_cmn_snd_ev.wwev`, `pl_prop_cmn_snd_bk.wwbk`: the game's `sound/pl/` files of the same name (player prop sound event list and bank list), for the sound feature.
