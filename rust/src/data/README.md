# Built-in data (not in the repo)

The exe embeds three files that come from the game or from an MMD model, so they are not committed:

| File | From |
|---|---|
| `vanilla_co00_06.lmt` | game file `hm/common/mot/co00_06/co00_06.lmt` (unpacked chunks) |
| `hunter_skeleton.bin` | made by `--make-builtin` from the hunter body model `pl/f_equip/pl119_0000/body/mod/f_body119_0000.mod3` |
| `gigi_skeleton.pmx` | made by `--make-builtin` from an MMD model `.pmx` with standard bone names (bones only are kept) |

First build: create the three files empty, build, then run

    MotionConverter.exe --make-builtin <model.pmx> <f_body119_0000.mod3>

from the `rust` folder (writes the two skeleton files), copy `co00_06.lmt` in as `vanilla_co00_06.lmt`, and build again.
