# VIctory-Neo

> **We're back.** VIctory-Neo is public again: the Xbox Series build of the
> title running natively on Windows, from your own files. The best fixes from
> across the VIctory forks, pulled together and measured in game, change by
> change: **33 fps at 1440p on an RTX 3090 Ti, 66 with frame generation**,
> mirrors that reflect, and every shader translated on NVIDIA cards. Issues,
> discussions and pull requests are open to everyone.
>
> Links to issues and pull requests from before 7 December lead to our private
> repository, where collaborators can open them.

**The Xbox Series build of the title, running natively on a Windows PC from
your own files: 33 frames a second at 2560x1440 on an RTX 3090 Ti, 66 on
screen with frame generation.**

VIctory-Neo is a build of [VIctory](https://github.com/Marvisak/VIctory), the
compatibility layer that runs an Xbox Series title natively on Windows. The
title's own x86-64 code runs on your processor; the layer provides the
console's system calls and translates its graphics to Direct3D 12. Neo takes
the newest work of the projects it is [built on](#built-on), measures every
change in the game, and keeps what holds.

> **No game files are here, and none ever will be.** You need your own legally
> obtained dump of the title's Xbox Series build v1.0.2.1. This project is not
> affiliated with or endorsed by the title's developer or publisher, nor by
> NVIDIA or AMD. See [docs/asset-policy.md](docs/asset-policy.md).

## Where it stands (1 December 2026)

| | |
|---|---|
| **Runs** | Measured here: the boot screens, the account picker, the opening cutscene and the prologue's cell, in order; the first house and its deck from a save. Players report hours of chapter 1 and the open city ([issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10), [issue 43](https://github.com/VIctory-Neo/VIctory-Neo/issues/43)); that is not measured here. |
| **Speed** | On an RTX 3090 Ti with a Ryzen 9 9950X3D: **33 to 34** frames a second rendered and **66 to 68** shown at 2560x1440; **38 to 39** at 1920x1080 on the Series S profile. [The table](#frame-rates) has the scenes. |
| **Picture** | Characters, hair, clothes, textures, sky, sun and shadows are drawn. Mirrors reflect. On an NVIDIA card no shader of the title is left untranslated. |
| **Light** | The title's own ray tracing does not run fast enough yet. An estimate stands in for bounce light and reflections: rooms are lit, reflections are blurry. |
| **Upscaling and frames** | DLSS upscaling and frame generation on every RTX card (20, 30, 40, 50). The frames in between are made by AMD FSR 3, built in: it is what the numbers above use, on an RTX 3090 Ti. NVIDIA's own DLSS frame generation runs on RTX 40 and 50, and on RTX 20 and 30 through an optional mod. Cards without DLSS (Radeon, Arc, GTX) get AMD's own upscaler in DLSS's place by themselves, and FSR 3 frame generation runs on it (`--framegen 2`): confirmed on a Radeon RX 6600 by its owner, and every mode measured here on the RTX card with DLSS left out. [Quick start](#quick-start) has the commands. |
| **Input** | A controller, or keyboard and mouse: the mouse aims the camera directly (no stick in between), a PC key layout, and the game's prompts show the keys you press. |
| **Needs** | Windows 10 or 11, a Direct3D 12 card with mesh shaders (measured on NVIDIA RTX; AMD runs, with less attention) and an SSD. **A card with 8 GB works** on the Series S profile (measured by the owners of an RTX 4060 Ti and a Radeon RX 6600). **32 GB of RAM runs the heaviest settings at full speed** (on a stand-in). **16 GB is not enough yet**: a real 16 GB PC ends after a few minutes of chapter 1 whatever its page file, at Windows' limit on the memory a card shares with the PC. [What it needs](#what-it-needs) has the numbers. |
| **Memory** | Once a scene has loaded the game holds **6 to 16 GB** in memory where it held 40 (about 11 GB of it is the title's own, as on the console): what it does not touch is handed back to Windows, by its size and at once when the PC runs short. On by default on every PC; `--keep-memory` turns it off. All of it goes back the moment the game closes. [docs/memory.md](docs/memory.md). |
| **Not right yet** | [The list](#what-is-not-right-yet): no ray tracing, title cards under frame generation, dark screens, late frames when the camera swings, a PC with 16 GB. |

## Quick start

Build the program, fetch the upscalers' files, make the shaders ahead, then
start the game from a shell (or from a file you double-click) with the line
for your PC.

### 1. What you need

- Windows 10 or 11, and an SSD with room: the display driver's shader
  cache for the title grows with every update (65 GB here after many), and
  the page file may need 10 to 36 GB to grow into
  ([below](#windows-settings-to-check-once)).
- A Direct3D 12 card with mesh shaders and shader model 6.6. NVIDIA RTX is
  what is measured here; AMD Radeon runs, with less attention.
- 32 GB of RAM or more (16 GB is [not enough yet](#what-it-needs)), and a
  page file Windows manages ("System managed size").
- [Rust](https://rustup.rs) and the Visual Studio Build Tools with "Desktop
  development with C++" (to build it).
- **Your own dump** of the title's Xbox Series build v1.0.2.1: the folder
  with `game_scarlett_master.exe` in it. Nothing is written into that folder
  (only a `Saves` folder beside it, when you use F1's EXPORT SAVE).

#### Windows settings to check, once

These are settings of Windows and of the PC, not of Neo. The first decides
whether the game can load the world at all; the others mean fewer freezes
or more room, and the game runs without them.

1. **The page file: "System managed size", on a drive with room.**
   Settings > System > About > Advanced system settings; under
   Performance, Settings > Advanced > Virtual memory: Change. Windows gives
   programs memory out of RAM plus page file (commit), and over a start
   into chapter 1 the PC's commit rose here by up to 45 GB on the Series X
   profile and 34 GB on Series S, beside what else is open. Neo asks
   Windows for that room at the start (46 and 35 GB), and a page file that
   Windows manages grows into it then and stays grown until Windows
   restarts. A page file of a fixed size cannot grow: then the start says
   so in a line starting `memory`, with the size to set on that PC. If you
   set a size yourself (Custom size), at least this, with about 6 GB in use
   by Windows and the rest:

   | RAM | Series X | Series S |
   |---|---|---|
   | 64 GB | none needed | none needed |
   | 32 GB | 20 GB | 10 GB |
   | 16 GB | 36 GB | 25 GB |

   With no page file at all, a PC of 32 GB or less closes the game in the
   world's load.
2. **Resizable BAR on, on a PC of 16 GB.**
   AMD calls it Smart Access Memory. It is turned on in the PC's firmware
   (BIOS or UEFI: "Above 4G Decoding" and "Re-Size BAR Support"), and
   NVIDIA Control Panel > System Information then shows "Resizable BAR:
   Yes". With it, such a PC on the Series S profile keeps part of the
   game's memory in the card's own memory instead of in the PC's memory
   that Windows lets the card share, which is what a 16 GB PC runs out of
   ([what it needs](#what-it-needs)): up to 3 GB with a card of 12 GB or
   more, and up to 2 GB with a smaller card, whose textures are then held
   to 80 % of it (from 3 December, with `victory play`). The log's line
   `card memory the CPU maps supported=true` says it is there. Without it
   nothing breaks: that memory stays where it was.
3. **Developer mode, if you want it: fewer freezes on NVIDIA cards.**
   Settings > System > For developers > Developer Mode (Windows 10:
   Settings > Update & Security > For developers). Only with it does
   Windows let Neo switch off the display driver's background shader work,
   which here cost one freeze of about half a second a few minutes into the
   world and up to a second more at its load. It also lets apps from
   outside the Microsoft Store be installed, so it is your choice; the log
   says which it is ([below](#what-to-expect-at-the-first-starts)).
4. **A current graphics driver**, and the shaders made again after each new
   one ([step 4](#4-make-the-shaders-ahead-once)).
5. **Nothing else open that you do not need** on a PC of 32 GB or less:
   browsers and launchers hold memory too.

### 2. Build it

In PowerShell:

```powershell
git clone https://github.com/KyleS98/VIctory-Neo
cd VIctory-Neo
cargo build --release --locked -p victory
```

The program is `target\release\victory.exe`. To update later: `git pull`,
then the same `cargo build` line.

### 3. Fetch the upscalers' files, once

```powershell
target\release\victory.exe get-dlss     # NVIDIA's DLSS and frame generation files (RTX cards), from NVIDIA's GitHub
target\release\victory.exe get-fsr      # AMD's FSR files (every card: FSR 3 frame generation, AMD's upscaler), from AMD's GitHub
```

`play` asks for them by itself the first time they are needed; these lines
just get it done up front. On Windows 10, `play` also fetches Microsoft's
newer Direct3D 12 runtime by itself (`get-d3d12`).

### 4. Make the shaders ahead, once

```powershell
target\release\victory.exe preload "D:\MyDump"
```

Give the folder of **your** dump. It takes 15 to 30 minutes on a fast
processor (27 minutes here on 1 December for 88,610 pipelines), longer on a
slower one. Stopped, it goes on where it was the next time. Without it the
game still runs, but the first launches stutter while the driver compiles
each pipeline the first time it is drawn. **Run it again after an update
that changes the shaders** (the notes of such an update say so, as the one
of 1 December did), and after a new graphics driver. `play ... --preload`
does the same before starting the game.

**After updating on 3 December, run it once more, however you ran it
before; if you updated twice that day, once more after the second.** Both
of that day's updates change the shaders (the particles' light atlas, then
the folded programs' lane masks; see [What Neo adds](#what-neo-adds)). Also, before it, this line on its own (not
from `play ... --preload` or F1) translated the shaders under other settings
than the game starts with, so the game found none of them and translated
them all again at its first start. It now takes the game's settings for
that, and says so in its first line ("Translating with the settings the
game starts with").

### 5. Start the game from a shell

The line is `victory.exe play`, the path of your `game_scarlett_master.exe`,
then the options for your PC (the table below). From the `VIctory-Neo`
folder in **PowerShell**:

```powershell
target\release\victory.exe play "D:\MyDump\game_scarlett_master.exe" --series-s --dlss quality
```

If the path of `victory.exe` itself is in quotes (it has spaces), PowerShell
needs `&` in front:

```powershell
& "C:\My Tools\VIctory-Neo\target\release\victory.exe" play "D:\MyDump\game_scarlett_master.exe" --series-s --dlss quality
```

In **Command Prompt** (`cmd`) the same line works without the `&`.

**A file to double-click.** Put your line in a text file named, say,
`play.cmd`, with full paths:

```bat
@echo off
"C:\Games\VIctory-Neo\target\release\victory.exe" play "D:\MyDump\game_scarlett_master.exe" --res 1440 --dlss performance --framegen 2 --fg-type fsr --smooth --native-mouse --keys pc %*
```

`%*` passes on anything you add after the file's name when you start it from
a shell (`play.cmd --fps 30`). A start with no command at all, `victory.exe`
on its own beside `game_scarlett_master.exe` (a double click on it), is
`play` with nothing added.

### 6. Pick the line for your PC

Each line is complete: put your own path where it says `<exe>`. Add
`--native-mouse --keys pc` to any of them to play with keyboard and mouse
([below](#keyboard-and-mouse)). "Rendered" is what the game draws; frame
generation shows twice that.

| Your PC | The line | What it gives, and where that was measured |
|---|---|---|
| **RTX 30, 40 or 50 with 12 GB or more, 8 or more cores, 32 GB of RAM** (the test PC: RTX 3090 Ti, Ryzen 9 9950X3D) | `victory.exe play <exe> --res 1440 --dlss performance --framegen 2 --fg-type fsr --smooth` | 2560x1440 from a 1280x720 scene, FSR 3 frame generation: **33 to 34 rendered, 66 to 68 shown** in the prologue's cell; about 28 in the walk with camera turns. On a 16-core Ryzen 9 add `--set VICTORY_THIN_THREADS=6`: fewer late frames in the turns here, the same speed |
| **RTX 40 or 50, NVIDIA's own frame generation** | `victory.exe play <exe> --res 1440 --dlss performance --framegen 2` | `--framegen 2` picks DLSS frame generation by itself on these cards (`--framegen 4` on an RTX 50). Not measured here; owners of an RTX 5070 Ti report 19 to 21 rendered in the open world ([issue 39](https://github.com/VIctory-Neo/VIctory-Neo/issues/39), [issue 43](https://github.com/VIctory-Neo/VIctory-Neo/issues/43)) |
| **A 1920x1080 monitor, any RTX** | `victory.exe play <exe> --series-s --dlss quality --framegen 2 --fg-type fsr --smooth` | the Series S profile: 1920x1080 from a 1280x720 scene: **36 rendered, 72 shown** in the cell here; 38 to 39 without DLSS and frame generation (`--series-s --dlss off`) |
| **A card with 8 GB** (RTX 3060 Ti, 4060, 4060 Ti, 5060; RX 6600, 7600) | `victory.exe play <exe> --series-s --dlss quality --smooth` (RTX) or `victory.exe play <exe> --series-s --smooth` (Radeon) | Settings for a small card are applied by themselves under 9 GB (textures held to 1024 texels a side, fewer kept back). 11 to 18 rendered in chapter 1 on an RTX 4060 Ti and an RX 6600, by their owners. Frame generation takes 1 to 2 GB of such a card: add `--framegen 2` only if textures keep up (white faces or black ground mean they do not) |
| **Radeon, Arc or GTX** (no DLSS) | `victory.exe play <exe> --series-s --framegen 2` | AMD's own upscaler takes DLSS's place by itself, with FSR 3 frame generation: hours of play on a Radeon RX 6600 by its owner; 36.5 to 37.3 rendered here with DLSS left out. Radeon RX 9000: `--fg-type fsr4` for FSR 4, which has not run here |
| **A processor with six cores** (Ryzen 5, Core i5) | add `--smooth` to the line for your card | Four threads translate the game's draw calls by themselves on six cores (from 7 December; three before). On a stand-in for a slower six-core processor that took the walk from 19.9 to 22.0 and 23.8 frames a second, with a third to a sixth of the frames over 50 ms ([what changed](docs/neo-changes.md)). A real Ryzen 5 7500F went from 16.6 to 19.0 rendered in a heavy part of the city with a set of thread switches and a full preload ([issue 43](https://github.com/VIctory-Neo/VIctory-Neo/issues/43), not measured here) |
| **RTX 20 or 30, more frames with a mod** | `victory.exe play <exe> --series-s --dlss quality --framegen 4 --fg-type dlss --set VICTORY_MFG_UNLOCKER=1` | someone else's mod for DLSS frame generation on these cards (`get-mfg` first; [details below](#upscaling-and-frame-generation-in-detail)): 22.5 rendered, 92 shown here; FSR 3 at 2x answers faster |
| **A laptop** | the line for its card | The game plays on the laptop's own graphics card, not on the processor's graphics, by itself. Plug it in. Switching the graphics mode (MUX) to "discrete" in the maker's tool is not needed. On an MSI laptop it asked for the BitLocker recovery key at the next start, so have the key at hand before you switch it ([issue 46](https://github.com/VIctory-Neo/VIctory-Neo/issues/46)) |
| **16 GB of RAM** | `victory.exe play <exe> --series-s --dlss quality` | Not enough yet: with the old defaults a real 16 GB PC ended after a few minutes of chapter 1 whatever its page file ([what it needs](#what-it-needs)). The best chance: Resizable BAR on, a page file Windows manages (25 GB or more if you set it yourself) and nothing else open. With Resizable BAR such a PC on the Series S profile keeps up to 3 GB (a card of 12 GB or more, from 2 December) or 2 GB (an 8 GB card, from 3 December) of the game's memory out of what it runs out of; with those 2 GB set by hand, the owner of a 16 GB PC with an RTX 4060 Ti played 20 to 36 minutes ([Windows settings](#windows-settings-to-check-once), [issue 26](https://github.com/VIctory-Neo/VIctory-Neo/issues/26)) |

**The F1 menu wins over the line.** What you choose in F1 (console profile,
picture size, DLSS mode, frame generation and its type, frame rate cap) is
saved in `%LOCALAPPDATA%\victory\victory-settings.txt` and used on every later
start, whatever the line says. If an option seems to do nothing, look in F1,
or delete that file to start from the line again. `--fsr` and `--set` are
not in the menu and always count.

### While you play

- **F1** is the settings menu, **F3** the stats panel (frame rate, frame
  times, memory). With `--native-mouse`, **F5** lets go of the mouse and
  takes it again, and `[` and `]` change its sensitivity.
- Logs are in `%LOCALAPPDATA%\victory\logs`, one per start; the window shows
  its name on the line starting `Log:`. Caches, saves and settings are under
  `%LOCALAPPDATA%\victory` too. (F1's EXPORT SAVE and IMPORT SAVE keep their
  zips in a `Saves` folder beside the game: the one thing written there, and
  only when you ask.)
- **Saves from the PS5 version can be brought over**, each into a free
  slot: `victory.exe import-ps5-save <zip>` with the game closed
  ([docs/ps5-save-import.md](docs/ps5-save-import.md)). The decrypted zip
  that Garlic's tools give is taken as it comes, and those work with an
  unmodified PS5.

### What to expect at the first starts

- **Without the preload the first launches are slow, and that is expected.**
  The first start translates the title's shaders (minutes) and the driver
  compiles each pipeline the first time it is drawn. Each launch writes down
  what it needed, so it gets smoother over the first two or three.
- **The game no longer ends itself after a long stall.** The title closes
  when no frame has begun for half a minute (a write to address 0 at
  `+0x23cf683` in the log: most "Failed" reports were this). From 1 December
  its watchdog is told to stand down, so a stall is waited out
  (`--set VICTORY_TITLE_WATCHDOG=1` leaves the title's own behaviour). A
  stall is still a stall: after ten seconds without a frame the log says
  where every thread was.
- **On NVIDIA cards the world's load no longer stops for half a minute**
  (from 1 December). The stop in the prison cell, 1 to 38 seconds in seven
  of seven runs here, was NVIDIA's driver reading the whole of a 16 GB file
  of its shader cache, record by record, while it held its lock: its
  background work opens that file the first time it runs. That work is now
  off on NVIDIA cards, and the longest frame of the load was under 0.3
  seconds in eight runs of eight. It costs about 0.25 frames a second
  standing still in the cell (33.5 against 33.7); walking with camera turns
  it is the same speed with fewer long frames. `--set
  VICTORY_D3D12_BACKGROUND=1` turns it back on. Details:
  [docs/neo-changes.md](docs/neo-changes.md), item 42.
  **Windows takes that switch only in developer mode** (Settings > System >
  For developers). Without it the work stays on, whatever the driver, and
  the log says so with a warning that starts `the driver keeps its
  background shader work on`. In the cell that cost one freeze of about half
  a second a few minutes into the world, and up to a second more at the
  load (2 December; [docs/neo-changes.md](docs/neo-changes.md), item 51).
  Developer mode also lets apps from outside the Microsoft Store be
  installed, so turning it on is your choice.
- **A line starting `memory`** at the start means Windows has less memory
  to commit (RAM plus page file) than the game takes. The start then asks
  Windows for the room before the game runs: a page file Windows manages
  grows and stays grown, and the line says so. If it cannot (a page file of
  a fixed size, or turned off), the world's load will run into it and the
  game will close: set the page file to "System managed size" on a drive
  with room, or to the size the line names for your PC
  ([Windows settings](#windows-settings-to-check-once), item 43 of
  [docs/neo-changes.md](docs/neo-changes.md)).
- **The first start asks once whether to download NVIDIA's DLSS files**
  (RTX cards), if `get-dlss` was not run. Either way works.

### Upscaling and frame generation, in detail

**Frame generation on every RTX card, 20 and 30 included**: AMD FSR 3 makes
the frames in between, DLSS does the upscaling (`--fg-type fsr`). No mod is
needed for it. On an RTX 40 or 50, `--framegen 2` (or more, on an RTX 50)
uses NVIDIA's own DLSS frame generation instead; that was not measured here.
NVIDIA's library turns it down on older cards: on the RTX 3090 Ti here it
logs "Disabling DLSS-G since it is not supported on current hardware", and
the layer uses FSR 3.

**Frame generation without DLSS: Radeon, Arc, GTX.** FSR 3 frame generation
needs an upscaler that hands it the scene's depth and motion. On a card
without DLSS, AMD's own upscaler (FSR, from the same FidelityFX files) takes
DLSS's place by itself, at the `quality` size, once AMD's files are on the
PC. `--fsr` with a mode (`native`, `quality`, `balanced`, `performance` or
`ultraperformance`: the scene's size, as for DLSS, in the table under
[launch options](#launch-options)) picks another size, or puts AMD's
upscaler in DLSS's place on an RTX card too; `--fsr off` leaves the game's
own upscaling. On a Radeon RX 6600 its owner ran `--fsr quality --framegen
2` for several hours in chapter 1 with no crash
([issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10)): "much
smoother in cutscenes and driving". One fault is known: in letterboxed
cutscenes the black bars' edges smear into the picture while the camera
moves. Measured here on the RTX 3090 Ti with DLSS left out, as a stand-in
for a card that has none, two runs each: 36.5 and 37.3 rendered, 73 to 75
shown, on the Series S profile (37.0 and 74 with DLSS), and 34.3 and 34.5,
69 shown, at 2560x1440 from a 1280x720 scene (`--res 1440 --fsr
performance`; 33.1 and 33.2 with DLSS). It has not run on an Arc or a GTX
yet: a report from one is welcome. With `--fsr off` and without DLSS,
`--framegen` is taken and does nothing.

**Up to 132 shown on an RTX 20 or 30, with a mod.**
[MFG Unlocker](https://github.com/dashdogy/MFG-Unlocker) is someone else's
mod (MIT licence, not signed): it lets DLSS frame generation, and more than
one generated frame per real one, run on RTX 20 and 30 cards. `get-mfg`
fetches the release it was written for and checks it against its published
SHA-256; it is loaded into `victory.exe` only when you turn it on
(`--set VICTORY_MFG_UNLOCKER=1`, or F1, MFG UNLOCKER). `--framegen` takes 2
to 6. Backspace opens the mod's own menu, which also opens by itself on its
first start. **The trade-off:** DLSS frame generation costs this card more
than FSR 3 does (22 to 24 real frames a second instead of 27), and frame
generation never makes the game answer faster: at 4x you see 92 frames a
second, but the game still reacts at about 22. For the quickest response use
FSR 3 at 2x, or no frame generation. Keep the shown rate under your
monitor's refresh rate.

**DLSS** (every RTX card), **AMD FSR 3 frame generation** (every card) and
**DLSS frame generation** (RTX 40 and 50 by NVIDIA's rule; RTX 20 and 30
with the mod above) come with the tree this is built on. Their files are
NVIDIA's and AMD's, under their licences, fetched from their own GitHub by
`get-dlss` and `get-fsr` and never part of this repository;
[docs/dlss.md](docs/dlss.md) has the details.

**Other lines** (every option and its values: [launch options](#launch-options)):

| Line | What it does |
|---|---|
| `victory.exe play <exe>` | Series X profile, 2560x1440, DLSS Quality on an RTX card (the scene 1706x960), no frame generation |
| `victory.exe play <exe> --series-s --s-1440 --dlss performance` | experimental: the Series S profile with a 2560x1440 picture (38 here, 34 and 68 with frame generation). Only at DLSS Performance: another scene size stops the title at its start, so since 3 December another mode is run at performance in its place |
| `victory.exe play <exe> --res 1080to1440 --dlss off` | Series X, a 1920x1080 scene that the game upscales itself to 2560x1440 (26 here on the build of 27 November) |
| `victory.exe play <exe> --res 4k --dlss performance` | Series X at the console's own 3840x2160, from a 1920x1080 scene. Not measured here |
| `victory.exe play <exe> --series-s --fps 30` | the title's own frame rate |
| `victory.exe play <exe> --series-s --keep-memory` | the game's untouched memory is left with it (handing it back to Windows is the default) |
| `victory.exe play <exe> --series-s --set VICTORY_X=1` | add or override one of the layer's switches |

### Launch options

Everything `play` takes, with every value each option accepts.
`victory.exe play --help` prints the same list. **Bold** is what you get when
the option is left out.

| Option | Values | What it does |
|---|---|---|
| `--series-s` | none | The Series S profile: a 1920x1080 picture from a 1280x720 scene. Faster and softer. Left out, it is the Series X profile: sharper, slower. |
| `--res` | **`1440`**, `1080to1440`, `4k` | Series X profile only. `1440`: a 2560x1440 picture. `1080to1440`: the same picture from a 1920x1080 scene that the game upscales itself; it counts only with no upscaler on (`--dlss off`, no `--fsr`). `4k`: the console's own 3840x2160 picture. |
| `--s-1440` | none | With `--series-s`: a 2560x1440 picture in place of 1920x1080. Experimental. The title starts only with the upscaler at performance (a 1280x720 scene; another size stops it at its start), so from 3 December another DLSS or `--fsr` mode runs at performance, and without an upscaler the picture stays 1920x1080; the start says so in a `note` line (`--set VICTORY_S_FULL_SCENE=1`: as asked all the same). |
| `--dlss` | `off`, `dlaa`, **`quality`**, `balanced`, `performance`, `ultraperformance` | NVIDIA DLSS makes the picture from a smaller scene (RTX cards; `get-dlss` fetches its files). The mode is how small the scene is: see the next table. `off`: the game's own upscaling. On a card without DLSS it is off whatever is asked. |
| `--fsr` | **`auto`**, `off`, `native`, `quality`, `balanced`, `performance`, `ultraperformance` | AMD's FSR makes the picture in DLSS's place (`get-fsr` fetches its files). `auto`: `quality` on a card without DLSS (Radeon, Arc, GTX), nothing on an RTX card. A mode: that size, on any card, and DLSS is left out. `off`: the game's own upscaling. The modes are DLSS's, with `native` for `dlaa`. Every mode was run here on both profiles on 30 November, and `quality` on a Radeon RX 6600 by its owner. |
| `--framegen` | `2`, `3`, `4`, `5`, `6`; left out: **off** | Frame generation: how many frames are shown for each one rendered. It needs an upscaler (`--dlss` or `--fsr`); without one it is taken and does nothing. AMD FSR 3 shows 2 at most, whatever is asked. |
| `--fg-type` | **`auto`**, `dlss`, `fsr`, `fsr4` | Which frame generation `--framegen` turns on. `auto`: NVIDIA's DLSS frame generation where the card has it (RTX 40 and 50), AMD FSR 3 everywhere else. `dlss`: NVIDIA's only (needs `--dlss`). `fsr`: AMD FSR 3 on any card. `fsr4`: AMD FSR 4, experimental, for the Radeon RX 9000 series; it has not run here. |
| `--framegen-ready` | none | Frame generation loaded but off at the start, so that F1 can switch it on while you play. Not the default, because ready-but-off cost an RTX 5070 Ti frames (14 a second against 20). |
| `--fps` | `1` to `1000`; **`1000`** is no cap | Frames a second at most. `30` is the game's own rate. |
| `--smooth` | none | Even frames: the rate follows what the scene holds, so frames wait for their turn instead of coming as they are made. A little slower than uncapped, and steadier. `--fps` still caps it. |
| `--native-mouse` | none | The mouse aims the camera directly, with no stick in between ([keyboard and mouse](#keyboard-and-mouse)). |
| `--keys` | `pc`, or `pc,G=Y,Space=A` | A key layout in place of a controller; single keys may follow the layout's name. |
| `--keep-memory` | none | Leaves the game's untouched memory with it. Left out, that memory is handed back to Windows (6 to 16 GB in use where it was 40): [docs/memory.md](docs/memory.md). |
| `--card-mb` | a number of MB; `0`: not looked for | The graphics card's own memory, for the settings a small card starts with (under 9,000: an 8 GB card). Found out by itself unless given. |
| `--texture-max` | a number of texels: `1024`, `2048`; **`0`** is no cap | No texture is kept larger than this many texels a side on the card, so more of them fit: softer up close. A card under 9 GB starts with `1024` by itself (`--set VICTORY_TEXTURE_MAX=0`: no cap there either). |
| `--preload` | none | Makes every shader before the game starts (15 to 20 minutes, once). |
| `--set` | `NAME=VALUE`, as often as needed | Adds or overrides one of the layer's switches: `--set VICTORY_X=1`. It is the only way in: `play` clears every `VICTORY_...` variable of the window it is started from, so that a start is the same on every PC. A name the layer does not read is ignored without a word. |

`--no-framegen-ready` and `--low-memory` are still taken: they are what a
start does without them now.

**The modes of `--dlss` and `--fsr`.** The mode is the scene's share of the
picture's width and height. A smaller scene is faster and softer.

| Mode | Scene's share | Series S profile (1920x1080 picture) | Series X profile (2560x1440 picture) |
|---|---|---|---|
| `dlaa` (`--dlss`), `native` (`--fsr`) | all of it | not there: `quality` is used (below) | 2560x1440: 24.6 |
| `quality` | 67 % | 1280x720: 36.5 to 37.7 | 1706x960: 31.4 |
| `balanced` | 58 % | 1113x626: 39.0 | 1484x835: 33.2 |
| `performance` | 50 % | 960x540: 39.8 | 1280x720: 34.3 and 34.5 |
| `ultraperformance` | 33 % | 640x360: 41.4 | 853x480: 37.5 |

The numbers are frames a second rendered with `--fsr <mode> --framegen 2`
(twice that shown) in the prologue's cell on the RTX 3090 Ti, DLSS left out,
on 30 November: one run each, three and two for the two ranges. They move
little from mode to mode because this scene is held by the processor's work
for each frame, not by the number of pixels; on a slower card the modes are
further apart. With no frame generation `--fsr quality` gave 38.3 on the
Series S profile and `--fsr performance` 37.2 on Series X.

On the Series S profile a scene as large as the picture (`--dlss dlaa`,
`--fsr native`, F1's 1920x1080 row) stops the title at its start: five of
five starts here, with either upscaler. The launcher uses `quality` there
and says so (`--set VICTORY_S_FULL_SCENE=1` if you want it tried as asked).

**Which upscaler goes with which frame generation.** One upscaler makes the
picture (DLSS or FSR, never both), and frame generation is chosen apart from
it:

| Upscaler | Frame generation | Options | Cards | Where it stands |
|---|---|---|---|---|
| DLSS | none | `--dlss quality` | RTX | what `play` does with nothing added |
| DLSS | AMD FSR 3 | `--dlss performance --framegen 2 --fg-type fsr` | every RTX | measured here: 33 rendered, 66 to 68 shown on the Series X profile |
| DLSS | NVIDIA DLSS | `--dlss quality --framegen 2 --fg-type dlss` | RTX 40 and 50; RTX 20 and 30 with MFG Unlocker | measured here only with the mod |
| AMD FSR | none | nothing to add on a card without DLSS; `--fsr quality` on any | any | measured here: 38.3 (Series S, `quality`), 37.2 (Series X, `performance`) |
| AMD FSR | AMD FSR 3 | `--framegen 2` on a card without DLSS; `--fsr quality --framegen 2` on any | any | hours of play on a Radeon RX 6600 by its owner; measured here on the RTX card with DLSS left out |
| AMD FSR | AMD FSR 4 | `--framegen 2 --fg-type fsr4` | Radeon RX 9000 | from upstream; it has not run here |
| AMD FSR | NVIDIA DLSS | none | none | not offered: the launcher sets NVIDIA's frame generation up only together with DLSS |
| the game's own (`--dlss off`) | any | none | any | no frame generation: `--framegen` is taken and does nothing |

**The other commands** (each once; `play` offers the first two by itself when
they are needed):

| Command | What it fetches or does |
|---|---|
| `victory.exe get-dlss` | NVIDIA's DLSS and frame generation files, from NVIDIA's GitHub (about 70 MB) |
| `victory.exe get-fsr` | AMD's FSR files, from AMD's GitHub (about 85 MB): FSR 3 frame generation and the upscaler for `--fsr` |
| `victory.exe get-mfg` | MFG Unlocker, someone else's mod (about 5 MB): DLSS frame generation on RTX 20 and 30 |
| `victory.exe get-d3d12` | Microsoft's newer Direct3D 12 runtime (about 22 MB), for Windows 10; `play` does it by itself where needed |
| `victory.exe preload <game folder>` | every shader made ahead, as `play --preload` does |
| `victory.exe import-ps5-save <zip or file>` | saves of the PS5 version, each into a free slot, with the game closed ([docs/ps5-save-import.md](docs/ps5-save-import.md)) |
| `victory.exe help <command>` | every option of a command, as this program has it |

**The F1 menu wins over these options** (step 6 of the
[quick start](#6-pick-the-line-for-your-pc)): what F1 saved in
`%LOCALAPPDATA%\victory\victory-settings.txt` is used on every later start.
With AMD's upscaler on, the menu's DLSS row reads "DLSS (AMD FSR IS ON)".

**Slow pipelines: a report, and a few prepared at the start** (advanced;
by aboudoux, pull request 41). `--set VICTORY_PIPELINE_WAIT_REPORT=1` logs
every wait for a pipeline and every host mesh pipeline creation of 50 ms or
more, with its `recipe` key (`victory_gpu::pipeline` at `info`). If the
same scene stalls on the same mesh pipelines with static samplers on every
run, they can be made before the game starts: run it once with the report
and `VICTORY_PIPELINE_BOOK=1`, look for `slow host mesh pipeline call` with
`accepted=true` and a positive `static_samplers` count, and copy the
32-digit `recipe` values to a text file, one a line, eight at most. On the
next run, with the same cache, set `VICTORY_LIVE_MESH_KEYS` to that file's
path. `process-local static mesh pipelines at startup` says how many were
prepared, and `process-local mesh pipeline hit` confirms the first reuse of
each. A key that is not in the cache's pipeline book is passed over.
Read the times first: calls of many seconds that all return at the same
moment are not those pipelines' own cost but calls waiting behind the
display driver, and preparing them changes nothing
([docs/neo-changes.md](docs/neo-changes.md), item 38).

### Experimental switches

These are off unless you set them. Each one says at the start of the log that
it is on. If the game crashes or the picture is wrong, start it without the
switch.

`--set VICTORY_MEMORY_SAVER=1` (NVIDIA cards): less of the PC's memory in use
while the world loads. The display driver's shader cache file for the game
leaves the game's memory about 20 seconds after the start instead of when the
PC runs short. `--set VICTORY_CACHE_FILES_EARLY=1` is the same part by itself,
on any card.

- **Measured gain** (RTX 3090 Ti, 64 GB, prison cell, 1440): peak working set
  29.7-30.7 GB against 40.6-41.8 GB, and 14 GB of the PC's memory free at the
  lowest point against 3.3-4.1 GB. The file is the driver's, 16 GiB on the
  test PC, so the gain is about as large as that file is on your PC.
- **It does not lower what the game commits**, so it does not help a PC whose
  RAM and page file together are too small. On the test PC commit was about
  2 GB higher for the first six minutes.
- **Frame rate**: at 1440 about 1 frame a second lower for the first three
  minutes in the world (35.2-35.8 against 36.3-36.7), the same afterwards; the
  same at 4K.
- **With 8 GB texture settings**: a few single frames of 55-118 ms in the
  first minutes.
- **Left out by itself** on AMD and Intel cards. (Until 2 December it was
  also left out where the driver keeps its background shader work on, which
  is every PC without Windows' developer mode; measured with that work on,
  the early pass added no stall.)
- **Not measured**: a PC with 16 or 32 GB, AMD and Intel cards.

Numbers: [docs/parity.md](docs/parity.md); what it does:
[docs/memory.md](docs/memory.md).

`--set VICTORY_WINDOWS_BAR_MB=3072`: up to 3 GB of the layer's windows over
the game's memory lie in the card's own memory, written through the bus, so
less of the PC's memory that Windows lets the card share is used. It needs
Resizable BAR ([Windows settings](#windows-settings-to-check-once)). It is on
by itself on a PC of 16 GB on the Series S profile: at 3072 with a card of
12 GB or more, and, from `victory play`, at 2048 with a smaller card, whose
textures are then held to 80 % of it (`=0` turns it off there); elsewhere
you set it.

- **Series X, the whole 24 GB card**: shared memory 10.0 against 13.1 GB at
  its peak, the same speed.
- **An 8 GB card's budget, Series S**: 7.5-7.8 against 9.9-10.8 GB, but about
  1 GB less of the card for textures and 51-72 frames over 50 ms against 2-4.
  So on an 8 GB card it may get a 16 GB PC further at the cost of stutter.

### Keyboard and mouse

For play with keyboard and mouse, add two options to the line you start
with:

```powershell
target\release\victory.exe play "D:\MyDump\game_scarlett_master.exe" --res 1440 --dlss performance --framegen 2 --fg-type fsr --native-mouse --keys pc
```

**`--native-mouse` (`VICTORY_NATIVE_MOUSE=1`): the mouse aims the camera directly.** The
title takes its camera from a controller's right stick alone; this puts the
mouse's raw counts into the camera instead, so there is no cap on how fast
you turn, no dead zone and none of Windows' pointer acceleration, and the
sensitivity drops by itself while aiming down sights. `[` and `]` change the
sensitivity while you play (`VICTORY_MOUSE_SENS`, 0.0015, keeps one), F5
lets go of the mouse and takes it again (it is let go by itself in pause,
on the map, in shops and in F1), the weapon wheel is picked with the mouse
and stepped with the scroll wheel, and in the driver's seat W and S are
throttle and brake, Left Shift and Left Ctrl tip the vehicle and F6 turns
the camera's own re-centring on and off. Also `VICTORY_MOUSE_INVERT_Y=1`.
It hooks the title's build 1.0.2.1 and is off unless asked for. Played by
hand on an RTX 3090 Ti on 29 November.

**The game's prompts show your keys.** With a key layout or native mouse
aiming on, the button pictures in the game's prompts are drawn as the keys
and mouse buttons that press them in your layout (Shift, Space, F, LMB,
RMB, Tab, the mouse for the camera). A start with a controller alone shows
the Xbox buttons as before, with nothing of the title changed;
`VICTORY_PROMPTS=gamepad` keeps them in any case, `VICTORY_PROMPTS=keys`
forces the keys. Prompts that animate (hold to do) keep their own pictures.

**`--keys pc` (`VICTORY_PAD_KEYS=pc`)** gives the keyboard this layout (the names are
the Xbox buttons; what each does is the game's choice):

| Key | Button | Key | Button |
|---|---|---|---|
| W A S D | left stick | Left Shift | A |
| Space | X | F | Y |
| R | B | Tab | LB |
| Q or E | RB | Left Ctrl | left stick's press |
| C or H | right stick's press | V | View |
| Enter | A | Backspace | B |
| Esc | Menu | arrows | D-pad |

`--keys pc,G=Y,Space=A` changes single keys.

Without native aiming the mouse can still be the right stick
(`--set VICTORY_MOUSE_CAPTURE=1`, or F1, MOUSE CAPTURE): it turns the camera
as a stick does, the left button is the right trigger, the right button the
left one. Its feel: `VICTORY_MOUSE_LOOK_SPEED` (pixels a second that are the
whole stick, 2400: lower turns more for the same hand),
`VICTORY_MOUSE_LOOK_DEADZONE` (percent, 20), `VICTORY_MOUSE_LOOK_VERTICAL`
(percent; negative turns up and down round), `VICTORY_MOUSE_LOOK_BANK`
(milliseconds of full turning kept after a fast flick, 350),
`VICTORY_MOUSE_LOOK=0` (off).

## Frame rates

Measured on one PC: **GeForce RTX 3090 Ti 24 GB** (driver 616.92), Ryzen 9
9950X3D, 64 GB RAM, Windows 11. Frame rates are the layer's own count (F3
shows it), medians over the 5-second readings of a run, hands off. Two runs
of one build differ by up to half a frame a second.

On the builds of 1 December (`main` 9230ed46 and 58882c50, after a full
preload):

| Scene | Profile | Frames a second |
|---|---|---|
| Prologue, the cell (4,700 to 4,900 draws a frame) | Series X at 2560x1440, DLSS Performance (the scene 1280x720), AMD FSR 3 frame generation | **33 to 34 rendered, 66 to 68 shown** (sixteen runs of 33.3 to 33.8, median 33.5; frames of 29.4 ms at the median, 36 at the 95th percentile, 43 at the 99th). The longest frame of the load, from the cell's first picture on, under 0.3 s in eight runs of eight |
| Prologue, the cell, walking with camera turns | the same, with `--smooth` | 27.7 and 28.4, with 21 and 26 frames late in the minute of turns |

On the build of 29 November:

| Scene | Profile | Frames a second |
|---|---|---|
| The first house's bathroom, by view | Series X at 2560x1440, DLSS Performance, AMD FSR 3 frame generation | 26 to 31 in play, 37 in its close shots |
| The deck behind the house | the same | 25 to 28 |
| Prologue, the cell (4,400 draws a frame) | Series S at 1920x1080, no DLSS | **38 to 39** (37.9 and 38.9; frames of 26 ms at the median, 31 at the 95th percentile, 33 to 35 at the 99th) |
| Prologue, the cell | Series S at 1920x1080, DLSS Quality and AMD FSR 3 frame generation | **36 rendered, 72 shown** (one run; frames of 27 ms at the median, 37 at the 95th percentile). In this run the pictures on the cell's wall came and went: see below |

Measured on earlier builds, not again since:

| Scene | Profile | Frames a second |
|---|---|---|
| Prologue, the cell | Series S, DLSS Quality and DLSS frame generation through MFG Unlocker (a mod), 2x / 3x / 4x / 6x (27 November) | 24 / 23 / 22.5 / 22 rendered; 48 / 72 / 92 / 132 shown |
| The first house, from a shared save | Series S at 1920x1080 (28 November) | 27 to 31 by view |
| Prologue, the cell | Series X, scene 1920x1080, 2560x1440 out (27 November) | 26 |
| Prologue, the cell | Series X, native 2560x1440 (27 November) | 23 |

No crash and no lost graphics device in the runs these numbers come from;
well over two hundred runs in five days, 3 to 6 minutes each, hands off.
Keyboard and mouse were checked by a script in one scene. Long sessions and
play by hand are **not measured here yet**.

On the same PC, fxceless/victory-fork's `main` of 28 November ran the same
cell at 17 to 19 frames a second.

## What it needs

Measured on 30 November and 1 December; how, and what a "stand-in" is, is in
[docs/memory.md](docs/memory.md).

| | What works | Measured on |
|---|---|---|
| **Graphics card with 8 GB** | Series S profile. The card stays under its budget (5.1 of 8 GB) at 11 to 18 frames a second in chapter 1 | an RTX 4060 Ti and a Radeon RX 6600, by their owners; a stand-in here |
| **A processor with six cores** | The walk with camera turns at 2560x1440 with frame generation: 27 to 28 frames a second where sixteen cores make 32 to 33, and four times the frames over 50 ms (about 200 in a minute of turns against 55). Steadier with `--smooth`. Six slower cores (the same six held to about 3.4 GHz, meant to be near a Ryzen 5 5600 but not measured against one; four translating threads since 7 December): the cell 28.6 and 28.9, the walk 22.0 and 23.8 with 154 and 87 frames over 50 ms in every 1,000. A real Ryzen 5 7500F with an RTX 5070 Ti (Series S, DLSS Quality): 16.6 in a heavy part of the city with the defaults, 19.0 with a set of thread switches and a full preload | stand-in (this PC's processor held to six cores); the 7500F by its owner ([issue 43](https://github.com/VIctory-Neo/VIctory-Neo/issues/43)) |
| **32 GB of RAM** | The heaviest settings (Series X at 2560x1440, DLSS Performance, frame generation) at 32 to 33 frames a second, as with 64 GB | stand-in |
| **A page file large enough** | RAM and page file together have to cover what the game commits, beside everything else that is open: over a start into the cell the PC's commit rose by up to 34 GB on the Series S profile and 45 GB on Series X (2 December, with an 8, a 12 and a 24 GB card; Windows' developer mode on or off made no difference). A PC of 32 GB with a page file of under 10 GB stood still as the world loaded and closed, three runs of three, with 8 to 9.5 GB of RAM free and 0.3 to 1 GB of commit left. "System managed size" on a drive with room ([Windows settings](#windows-settings-to-check-once) has sizes for a page file you set yourself). From 1 December the start says so when it is short (a line starting `memory`, and from 2 December the size of page file that would do on that PC), and asks Windows for the room first: a page file Windows manages grows then and stays grown, so the world's load finds it (`--set VICTORY_PAGEFILE_GROW=0`: not asked). It asks for 46 GB on Series X and 35 on Series S from 2 December, 40 and 32 before, which was up to 5 GB short. A refused commit of the title's memory is asked again for up to 20 s, and said in the log, where it ended the game at once ([issue 42](https://github.com/VIctory-Neo/VIctory-Neo/issues/42), items 43 and 52 of [docs/neo-changes.md](docs/neo-changes.md)) | a 32 GB PC with an RTX 3080, by its owner ([issue 38](https://github.com/VIctory-Neo/VIctory-Neo/issues/38)); this PC |
| **16 GB of RAM** | Not yet (on the Series S profile with Resizable BAR, a better chance from 2 and 3 December: below). A real 16 GB PC with an RTX 4060 Ti ran out of commit after 1 to 3 minutes of chapter 1 with a 24 GB page file; with a fixed 32 GB one commit held, and the runs ended after 2.5 to 3 minutes all the same, at the budget Windows gives the memory a card shares with the PC (half of it: 7.1 GB), which the layer's copies pass. The stand-in here (this PC with most of its memory locked away) ran the opening and the cell at 37 to 38 frames a second and could not show that limit, which follows the memory installed | the owner of the 16 GB PC ([issue 26](https://github.com/VIctory-Neo/VIctory-Neo/issues/26)); stand-in |
| **Memory in use** | 6 to 16 GB once a scene has loaded (up to 40 GB while the world loads and the driver makes its pipelines, and with `--keep-memory`). The title's own part is about 11 GB, as on the console | this PC |

What made that so:

- **The game's memory it does not touch is handed back to Windows**, by its
  size and at once when the PC runs short (on every PC; `--keep-memory`
  leaves it). On the 32 GB stand-in free memory fell to 263 MB while the
  world loaded; one hand-back later the run went on at 33 frames a second.
  Before this, the same thing in a real session, on a PC of 64 GB with other
  programs open, stood still for 17 seconds.
- **Cards under 9 GB start with settings of their own**, found on a real
  RX 6600 by its owner: held to a 7 GB budget, the test card ends 758 MB
  under it where it had ended 358 MB over, with more textures loaded. From
  30 November they also keep no texture larger than 1024 texels a side on
  the card: on that RX 6600 in the open world the median went from 14.6 to
  17.3 frames a second and the game no longer stood still for 3 to 10
  seconds while driving fast (its owner's runs over one route).
- **Nothing lingers when the game closes.** What it had committed goes back
  to Windows the moment it ends (37.5, 67.8 and 37.7 GB committed in all
  before, during and after a run), and with memory to spare nothing was
  written to the page file at all.

Not there yet: a PC with 16 GB. With a 32 GB page file commit no longer
runs out, but the next limit does: Windows lets a graphics card share half
of the PC's memory (7.1 GB of 16), and the layer's copies of the game's
memory for the card want more than that, about 4.9 GB of it in the 6 MB
"windows" over the game's streaming pool (measured on a real 16 GB PC with
an RTX 4060 Ti by its owner,
[issue 26](https://github.com/VIctory-Neo/VIctory-Neo/issues/26)). Making those
windows smaller is the open work there; two quick ways were measured on
30 November and do not do it (`docs/neo-changes.md`, item 29). Since
2 December a PC of 16 GB with a card of 12 GB or more (and Resizable BAR)
keeps up to 3 GB of those windows in the card's own memory on the Series S
profile: on a stand-in for it the shared memory's peak in the cell was 7.2
to 8.6 GB against 10.0 to 10.6, three runs each, at the same speed (a 16 GB
PC allows about 7.5; `docs/neo-changes.md`, item 52). Since 3 December
`victory play` does the same with a card under 9 GB, with up to 2 GB of
windows and the textures held to 80 % of the card: the owner of the 16 GB
PC with an RTX 4060 Ti, setting that by hand, played 35.9, 20.3 and 8.4
minutes (the last two closed by the owner) where the old defaults ended
after 2.5 to 3. It costs stutter and textures: on a stand-in for such a
card here, frames over 50 ms went from 13-17 to 51-55 in the cell, and
some textures (posters on the cell wall) stayed missing. On such a PC that
is the better trade; `--set VICTORY_WINDOWS_BAR_MB=0 --set
VICTORY_TEXTURE_ROOM_PERCENT=94` goes back to the old defaults. What ends
such a run now is a respawn, which adds 0.6 to 0.9 GB of windows within
seconds (`docs/neo-changes.md`, item 54).

## What is not right yet

- **No ray tracing.** The title traces its indirect light, reflections and
  some shadows itself, and no layer runs that fast enough yet. An estimate
  stands in for indirect light and reflections (foxhound's work): rooms are
  lit, reflections are blurry, lamps cast no shadows of their own. Mirrors
  reflect without it (below). `VICTORY_BVH_BUILDER=1` with
  `VICTORY_BVH_SIZE_COPY=1` runs the title's own rays: in the first house the
  room is then lit as it should be, at 28 to 31 frames a second where the
  estimate runs 42, and 13 to 24 where it runs 34 (Series S, DLSS Quality,
  on the build of 28 November).
- **The pipelines the console compiled are not loaded, and nothing is
  missing for it.** The title first asks for pipelines the console's driver
  compiled (`DeserializeGraphicsPipelineStateX` and
  `DeserializeComputePipelineStateX`); the layer refuses them, and the title
  makes each one from its shaders instead (counted in the cell: 2,048
  refused compute, 2,100 made; then 50,467 graphics made). The about 980
  draws a frame the frame line shows as dropped are the ray-tracing passes
  above, left out on purpose
  ([issue 44](https://github.com/VIctory-Neo/VIctory-Neo/issues/44)).
- **A room is dark while no window is in the picture.** The estimate works
  from what the picture shows: with the window behind the camera the room
  gets little light, and it brightens when the camera turns.
- **Haze through windows.** Bright views through glass (the cell's window)
  are smeared; cause not found yet.
- **Pictures on walls come and go in some runs.** The photo and the sheets
  of paper on the cell's wall vanish for seconds at a time in about half the
  runs at 2560x1440 (10 of 17 on the Series X profile since 28 November) and
  in a few on the Series S profile (2 of 17); in the other runs they never
  do (three runs grabbed fifteen times a second: there in all 4,097 grabs).
  It is so before and after the merge of 29 November, with and without DLSS
  and frame generation. Cause not found yet.
- **Title cards tear with frame generation.** The opening's "NINE MONTHS AGO"
  is torn where the scene moves behind the letters, in grabs taken eleven
  times a second; without frame generation it is whole. The title paints
  that card into the scene's own picture, so the generator moves it with the
  scene. The interface proper (HUD, prompts, subtitles) is a plane of its
  own and is not affected.
- **Screens that should glow are dark** (a phone's screen in the opening).
  By gtport646's finding ([issue 3](https://github.com/VIctory-Neo/VIctory-Neo/issues/3))
  the title scales what glows by what its rays found of the room, which
  without the rays is nothing; not confirmed in this tree.
- **Cloth looks faceted** in some close shots (a T-shirt's folds show their
  triangles: a cutscene at the first house's sink shows it). Not looked into
  yet, nor compared with the console.
- **Cards with 8 GB work** on the Series S profile (see "What it needs"
  above). With the old defaults the card went over its budget
  after a scene change, Windows paged its memory and the frame rate fell to
  2 or 3 ([issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10)).
  `victory play` now asks the card for its memory and starts a card under
  9 GB with settings of its own (no blocks for textures, idle textures let
  go sooner, less of the card kept back for render targets): held to a 7 GB
  budget, the test card ends 758 MB under it where it had been 358 MB over,
  with more textures loaded. On an RX 6600 the same settings gave 16 to 18
  frames a second in chapter 1 (ItzAdoman's measurement; no card of 8 GB
  here). From 30 November such a card also keeps no texture larger than
  1024 texels a side (`--texture-max`): 14.6 to 17.3 at the median in the
  open world on that RX 6600. Textures still wait on such a card (the ground
  in a village stayed black there), and frame generation takes 1 to 2 GB of
  it: with it on, drop any `VICTORY_TEXTURE_ROOM_PERCENT` of your own, so
  that the fifth of the card it needs stays free. Raising the texture lines
  of the title's own `settings.xml` (`texLodScale_*`, `maxTexUpgradesPerFrame`)
  seemed to help on that RX 6600 at first, but a later test by the same
  owner found the title writes its own values back into that file when it
  closes, and the textures' memory did not move: not established, and not
  advised. On a 16 GB card with frame generation an owner cleared grey faces
  with `--set VICTORY_TEXTURE_ROOM_PERCENT=90`
  ([issue 43](https://github.com/VIctory-Neo/VIctory-Neo/issues/43)); 10 and
  12 GB are not measured here.
- **A dark patch on a wall, in some runs: a cause found, and not yet
  counted out here.** In some runs (7 of some 55 on 28 November, 1 of 30 on
  1 December) the wall to the left of the character in the cell shows a
  dark patch with blocky edges for the whole run. gtport646 traced it
  ([issue 3](https://github.com/VIctory-Neo/VIctory-Neo/issues/3)) to a barrier
  the game records on a depth texture, which the layer put on only one of
  the texture's two host twins, so that the tiled lighting could read
  material classes still being written; sub-north's fix for it is in from
  1 December. On their RTX 4090: the patch in 2 launches of 5 before and
  0 of 12 after. Here it was too rare to prove by counting (5 runs with
  the fix, 0 with a patch); a run that still shows it is worth a report.
- **Windows seen from a dark room are very bright**, with a wide glow: the
  room gets less light than the title's own rays would bring it, and the
  picture is exposed for the room.
- **Hitches** when the title streams a new scene in, and during the first
  launches while shaders are translated and pipelines made (see below).
- **Rendered frames stop at 60 a second.** The title steps its world at
  least one frame of its own rate, 30, however short the frame was, so above
  30 it ran fast. `victory play` now gives it the rate 60 (as its own code
  takes it; `VICTORY_FRAME_INTERVAL_MS=16.667`), and the game keeps its
  speed up to 60 rendered frames a second: the same loop of an idle
  animation took 7.43 s at 36.9 frames a second, 7.33 s at 30, and 6.07 s at
  36.8 without the setting (measured on the build of the morning, at 37). `--fps 30` is the title's own rate. (Frames made
  by frame generation do not count.)
- **Frames come unevenly without a cap.** Uncapped, one frame differs from
  the next by 6.5 to 8 ms on average even standing still, and looking around
  a room brings late frames with rushed ones behind them. **Add `--smooth`**:
  the frame rate then follows what the scene holds, a whole rate the frames
  can keep, a little under what uncapped makes and much steadier
  ([docs/neo-changes.md](docs/neo-changes.md), item 20, has the numbers).
  Or name the rate yourself with `--fps 28` (30 where the scene sustains 33
  or more). Swings of the camera still bring late frames either way: what
  they are, and where the fix lies, is in items 18, 22 and 30.
- **Processors with six or eight cores hitched more than they had to**, and
  from 30 November start with fewer threads of the layer's own. On a
  processor of one group of cores (every Core, a Ryzen 5 or 7) the layer
  started eight threads to translate the game's draw calls whatever the core
  count. On a stand-in for six cores (this PC's processor held to six of its
  cores) the walk with camera turns had 406 and 355 frames over 50 ms in its
  minute with eight, 207 and 187 with three, at the same frame rate (26.8
  and 27.4 against 28.4 and 26.6). It is a quarter of the logical
  processors now, two to eight, and from 7 December at least four from
  twelve on: on six slower cores the three were busy all of every frame
  (item 62 in docs/neo-changes.md). `--set VICTORY_THIN_THREADS=2` is steadier
  still and slower (24.5 frames a second, 114 frames over 50 ms): worth a
  try on six cores with `--smooth`. One real six-core report so far (a
  Ryzen 5 7500F, [issue 43](https://github.com/VIctory-Neo/VIctory-Neo/issues/43))
  found its own set of thread switches faster in the city; not measured
  here yet.
- **Frame generation adds latency** (about one rendered frame), as it does
  in any game, and its in-between frames can smear fast motion.
- **Memory.** On this PC the game took 36 to 42 GB of RAM (40 at
  2560x1440 with frame generation), with a 24 GB card that it fills with
  textures. Most of that it never touches again (13 GB of it is the display
  driver's own shader cache), so the layer hands the untouched part back to
  Windows, whenever the game holds more than two fifths of the PC's memory
  (20 GB at most) and at once when the PC runs short: 6 to 16 GB in memory
  where it was 40 ([docs/memory.md](docs/memory.md)). That is the default on
  every PC, and `--keep-memory` turns it off. Before it, a
  session with other programs open ran the PC down to 2.6 GB free and stood
  still for 17 seconds. Closing what you can still helps. The title itself
  is about 11 GB of it, as on the console; what a PC adds, what is wasted,
  and what was tried on it is in item 23. (The driver's cache of this
  title's compiled shaders also takes room on disk, in NVIDIA's `DXCache`
  folder: 62 GB here on 1 December, after many updates; the driver keeps the
  programs of every earlier build. With the game closed, deleting the
  title's files there gives the room back; the next start then needs the
  preload again.) foxhound measures 20 GB in use (28 GB committed) on a
  32 GB PC with a 12 GB card.

## What Neo adds

What Neo does on top of the tree it is built on, each change measured in the
game. The full list, with the numbers of each, is in
[docs/neo-changes.md](docs/neo-changes.md).

- **Fewer stops while new pipelines are made** (3 December, evening; Kajcsi's
  [pull request 52](https://github.com/VIctory-Neo/VIctory-Neo/pull/52)): a draw no
  longer waits for a pipeline the driver has to compile, or one no free worker
  can take; it is drawn once the pipeline is there. On an RTX 4090 driving into
  streets not seen before, the seconds with a frame over 100 ms fell from 43 %
  to 2.9 % with this and other changes (Kajcsi's measurement); in the prison
  cell here, where the driver's cache is warm, nothing changed. **Run the
  preload once more after this update.**
- **Bars and clubs full of lit particles** (3 December; upstream's fix, by
  nyxctura; [issue 25](https://github.com/VIctory-Neo/VIctory-Neo/issues/25)):
  on cards with 32-lane waves the particles' light atlas held the card for
  up to 141 ms a dispatch there (6 to 12 frames a second in a bar of
  "Welcome Home" on an RTX 4090). It now runs at half the registers: in
  clubs on an RTX 4090 the card's wait fell from 35-75 ms a frame to about
  1 ms ([pull request 52](https://github.com/VIctory-Neo/VIctory-Neo/pull/52)).
  If a room is still that slow, say where on issue 25. **The first start
  after this update translates the shaders again and the driver compiles
  its pipelines again: run the preload once more.**
- **The prison cell's load no longer freezes on NVIDIA cards** (1 December):
  the 1 to 38 s stop was the driver checking a 16 GB file of its shader
  cache under its lock; its background work, which opened that file, is off
  on NVIDIA cards (item 42) where Windows' developer mode is on, the only
  case in which Windows takes that switch (item 51).
- **A PC short of memory to commit gets the room asked for at the start**
  (1 December, [issue 42](https://github.com/VIctory-Neo/VIctory-Neo/issues/42)):
  a page file Windows manages grows before the world loads, where the load
  used to run into the limit and close (item 43).
- **The game no longer closes after a long stall** (1 December, upstream's
  finding): the title's own watchdog is told to stand down (item 32).
- **DLSS model K by default on RTX 20 and 30 cards** (2 December). NVIDIA's
  default picks its newest models (M, L) in Performance and Ultra
  Performance, and those need FP8, which these cards lack: on an RTX 3090 Ti
  at 4K, DLSS took 3.56 ms a frame with the default and 1.83 ms with K. Other
  cards keep NVIDIA's default. F1 > DLSS MODEL (or `VICTORY_DLSS_PRESET`)
  picks any model, NVIDIA DEFAULT included (item 46).
- **DLSS's model by name or `auto`** (`VICTORY_DLSS_PRESET`), and a name this
  build does not know no longer stops the start (item 34).
- **Every compute program of the title runs on NVIDIA cards.** That tree's
  `main` refuses 38 of them on a 32-lane card since two stricter rules in
  its translator: the reflections' ray prepass, the temporal resolves, the
  particles' updates, the shadows' classification. Merged as it was, rooms
  came out white here and the sun did not reach characters. Neo takes both
  rules back out and carries a pull request of that tree (merged there since)
  that gives 17 of those programs an exact form. A full preload leaves no shader untranslated.
- **Rooms lit as they should be.** A table the title's lighting reads was
  never filled (a loop cut short), and everything lit indirectly came out
  at half to two thirds of its light. Filled, the cell's walls are 40 %
  brighter and the first house is close to the console's. Found by
  gtport646.
- **A mirror no longer goes dark for a frame** (1 December, from
  ScarlettPort): the light given to a mirror's view was skipped whenever
  the game's frame counter had moved on between two of its draws, 4 times
  in 158 views of the cell's mirror here; now 0 in 155.
- **Mirrors reflect.** The title draws what a mirror shows as a second view;
  two faults kept it empty and then black. The fix of the second went to
  that tree as a
  [pull request](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1762)
  and was merged there on 29 November.
- **A full card frees its textures while the PC is short of memory.** On
  PCs with 32 GB or less the card's own limit was not enforced, new textures
  waited and walls stayed black
  ([issue 7](https://github.com/VIctory-Neo/VIctory-Neo/issues/7)).
- **The layer's threads stopped standing in each other's way**: 30.7 to 39
  frames a second in the cell on the Series S profile, about half of it
  from where the threads run on a processor of two dies.
- **The game keeps its speed above 30 frames a second**, up to 60 rendered.
- **Less work for an NVIDIA card in every translated shader** (1 December,
  from foxhound): the console's max, min, median and "legacy" product are
  written in the card's own operations where those give the same bits.
  33.9 frames a second in the cell where it was 33.2 to 33.3. **The first
  start after this update translates the shaders again and the driver
  compiles its pipelines again: run the preload once more.**
- **Rooms without the white glow**: reflections indoors and the dust in the
  air are held to the light around them.
- **2560x1440**: the interface at the right size, and the Series S profile
  with a 2560x1440 picture as an experiment.
- **A pipeline cache left by other launches is dropped once** (it drew a
  shirt without its print), and **the Series S profile keeps the title's
  own upscaler** where no DLSS is set up (28.5 to 30.9).
- **Saves from the PS5 version, continued here**
  ([how](docs/ps5-save-import.md)): `victory import-ps5-save <zip or file>`,
  or the zip put into `Saves` and picked in F1's IMPORT SAVE. It takes the
  decrypted export of a PS5 save tool as it comes (Garlic Save Manager's,
  or garlicsaves.com's for an unmodified PS5), every story save in it and
  the autosave, each into a free slot. Ported from
  [ScarlettPort](https://github.com/ZigZagBoi1/ScarlettPort) with one fix:
  the file is left as it is, where the original rewrites the slot in it
  and the game then answers "Couldn't load" (tried here in both forms).
  Not yet tried with a save that came from a real console.
- **Carried pull requests** of that tree and of this one, with what each
  measured here: see the list and [Built on](#built-on).

## Built on

Neo is the newest link of a chain, and nearly all of the code is other
people's. (Since 1 December 2026 the repositories of Marvisak, fxceless,
trustno1-coder and ZigZagBoi1 (ScarlettPort), and the links into them in this
README, are no longer reachable on GitHub. The credits stand.)

- **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)**: the loader, the
  runtime, the Direct3D 12 back end and the shader recompiler.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** and the
  people whose pull requests it carries: where most of the layer grew up.
- **[readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)**:
  the base that first held 30 frames a second: list calls translated on
  eight threads, work done on the card instead of waited for, the light
  estimate, fewer stalls.
- **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**:
  the tree this one is taken from (its `main` of 2026-11-29, `f9dfb76f`,
  merged in whole): the launcher
  built into the program, the F1 menu, the stats panel, DLSS and frame
  generation, and the pull requests of its contributors.
- **Ahyildiz** ([#818](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/818):
  the reflections held indoors) and **ballsimulation**
  ([#501](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/501): the big
  card copies compared where written lately, in the tree and off unless
  asked for), whose open pull requests to that tree are carried here.
- **Remorc-e** (541: the interface's size at 2560x1440), **CowboyBingus**
  (1161), **Mikael Järvinen** (1014), **shreezzz** (1038),
  **BlackBookOfficial** (394) and **Ethan Anderson** (1094), whose open pull
  requests to that tree are carried too, and **gtport646**, who found the
  shader bins' fault and wrote it up here.
- **aventureroestelar-source**, whose
  [pull request 1504](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1504)
  to that tree (wave64 programs folded exactly onto 32-lane cards; merged
  there on 29 November) is what lets Neo run every compute program of the
  title on an NVIDIA card. **MaroonCoffee** and **lyufeng000**, whose native
  mouse aiming (that tree's pull requests 1570 and 1356) is what makes the
  game playable with a mouse here, and **MMaddoux** and **Xiaobonor** for
  the key prompts (1610, after Marvisak/VIctory 3433, and 2134).
  **RomanFama592**, whose open
  [pull request 1944](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1944)
  for cards of 8 GB is carried here.
- **Anxwiety**, whose report from a 16 GB PC with an RTX 4060 Ti
  ([issue 26](https://github.com/VIctory-Neo/VIctory-Neo/issues/26)) showed
  that the card held and commit did not, with the table to prove it;
  **thefrenchwickler**, who found the one program behind a room at 6 to 12
  frames a second ([issue 25](https://github.com/VIctory-Neo/VIctory-Neo/issues/25));
  and **101Leafy**, **Brazzo978**, **ghptc** and **OGShotz**, whose changes
  to that tree's write watch and copies (its pull requests 2834, 2971, 2795
  and 2116) are carried here.
- **Melow-code**, for seven pull requests here (the last two:
  [24](https://github.com/VIctory-Neo/VIctory-Neo/pull/24), a lock the present
  kept and waited for, and
  [22](https://github.com/VIctory-Neo/VIctory-Neo/pull/22), the fold's late
  mask joins): two flags of the scalar
  instructions ([8](https://github.com/VIctory-Neo/VIctory-Neo/pull/8), after
  TaynanGT's in Vice-Tay, and [12](https://github.com/VIctory-Neo/VIctory-Neo/pull/12)),
  BC7 indices in BCPack ([13](https://github.com/VIctory-Neo/VIctory-Neo/pull/13)),
  ten faults of the wave64 fold ([14](https://github.com/VIctory-Neo/VIctory-Neo/pull/14)),
  and the list of the five fixes of that
  tree Neo was missing most ([9](https://github.com/VIctory-Neo/VIctory-Neo/pull/9):
  the trees' culling, the transmission tiles, the faces, the ambient depth,
  the depth planes' views; their authors are EspressU, xss3009,
  Victorywillbeours222, JoeY54 and ghptc). **ZBZD-p**, whose precompile
  filter came here twice, through that tree and as
  [pull request 4](https://github.com/VIctory-Neo/VIctory-Neo/pull/4).
- **blazko88700**, whose log and clip from a Radeon RX 6900 XT
  ([issue 7](https://github.com/VIctory-Neo/VIctory-Neo/issues/7)) showed the
  card that never freed its textures, and **Luca121**, who found and fixed
  the same fault in that tree at the same time
  ([1772](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1772)).
  **PACDevX** and **ItzAdoman** for measured reports from an RTX 3090 and a
  Radeon RX 6600; ItzAdoman also found, switch by switch, the settings that
  cards of 8 GB now start with
  ([issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10)).
- **AwkGrep256**, whose host FidelityFX upscaler and FSR 4 frame generation
  in that tree
  ([c2717306](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/c2717306aae8a726db960ed869c55819ba6c492b),
  after **Marvisak**'s pull request 2751 there) is what `--fsr` and
  `--fg-type fsr4` run on, and **caiocpl**, whose
  [victory-low-end](https://github.com/caiocpl/victory-low-end) showed FSR 3
  frame generation on AMD's own upscaler on a Radeon RX 7600 (it names DexNom
  and beloooo for its part): the reason `--fsr` was tried here.
- And everyone those name: avatarmanz, DexNom, Belobug, Vice-Tay and more.
  Their READMEs are kept here: [VIctory on NVIDIA](docs/README-nvidia.md),
  [foxhound](docs/README-foxhound.md), [fxceless](docs/README-fxceless.md),
  with what each found in [docs/findings.md](docs/findings.md).

Before 2026-11-27 `main` held an earlier snapshot of fxceless's line. It is
still in `main`'s history, and our frame-rate work on that line (20 to 22
frames a second in the same cell, with a print missing from the picture) is
on the `integration/*` branches.

## Reporting a problem

Open an issue with your card, driver, processor, RAM, the command you ran
(the whole `victory.exe play ...` line, or your `.cmd` file's last line;
from a launcher, the switches it set) and what you saw, in words. The log of a run is under
`%LOCALAPPDATA%\victory\logs`; attach it, it holds no game data. **Never
attach anything from the game**: no files, dumps, shader dumps or
screenshots.

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE); the one file that is
not covered is named in [docs/asset-policy.md](docs/asset-policy.md).

Much of this code, in every link of the chain, was written with AI
assistance (here: Claude Code).
