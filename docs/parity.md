# Neo, Mandy and SandBar side by side: the bench (2 December 2026)

One command per row, the same scenes, the same checks before each run and one summary line after it, so that a later
change is judged against a table with a known spread and not against a single run taken by hand. This page says how
the table is made and what is in it so far. **The harness is built and checked for Neo and Mandy, and the timed queue
of Neo and Mandy was run on 2 December (04:18 to 04:56, every run valid), with three more runs taken afterwards as a
check (04:59 to 05:14). SandBar was not measured: the harness's memory guard stopped both of its starts before the
world, with 38 to 42 GB of the PC's memory free before them, and it was not started a third time that night (below).
Its ideas are judged by porting them into Neo behind switches, each measured with this bench.**

## The PC

Ryzen 9 9950X3D (16 cores in two dies), GeForce RTX 3090 Ti 24 GB (driver 616.92; the PC has two of these cards, and
the runs use the one the monitor is on: both cards have the same name in a run's adapter line, so the evidence is
`nvidia-smi`'s card 0, whose memory in use rises by about 12 to 16 GB in every run), 64 GB RAM, Windows 11 build 26200.
Free memory before a run was 38 to 45 GB: the PC's other programs held about 12.5 GB of working sets, and the
kernel's and drivers' pools about 9 GB more. On 30 November the same PC had 48 to 49 GB for the game (run `v3`: Neo's
working set 41.6 GB with 7.9 GB still free). SandBar's card pools (resizable BAR, the card's memory mapped for the
CPU) are made on this PC: its log shows its 47 MB card part mapped at the third try in one start and at the first in
the other.

## The builds

| Build | Source | Commit | How built |
|---|---|---|---|
| Neo | this repository, `neo/main` | 9ad502e1 | release (`cargo build --release --locked -p victory`), `victory-tools\bin\neo97` |
| Mandy | ProjectLeonida/mandy, d3d12 runtime | 99a29d10e | its launcher's `play` profile with diagnostics, `mandy-src\d3d12\target\play\leonida.exe` |
| SandBar | SandBar-developer/VIctory-SandBar, `main` | e8d65e5a (0.3.0) | release (`cargo build --release --locked -p victory` in its own folder, its own target folder), `victory-tools\bin\sandbar-e8d65e5a` |

SandBar's build was read before it was built: the toolchain is the same as Neo's (1.98.1), every crate in its lock
file comes from crates.io and is also in Neo's, `.cargo/config.toml` holds only an alias, and its build scripts read
files and run read-only `git` commands as Neo's do. The one difference that matters for a run is in
`apps/victory/build.rs`: the program is linked `/HIGHENTROPYVA:NO` so that the card's memory mapped for the CPU lands
in the title's address window.

## The method

Scripts, all outside the repository in `victory-tools`:

- `bench.sh [--dry] <build> <scene> [run] [extra options]`: one run. It refuses to start while a game or a build
  (`cargo`, `rustc`) runs, with under 20 GB free on C: or under 30 GB of free memory (`MINFREE`). It samples
  `nvidia-smi` every 2 s (`runs\<run>.smi`), writes what ran (`runs\<run>.bench`: build, exe, its SHA-256, its commit,
  the command, the date) and ends with `benchsum.py`'s line, also appended to `bench-results.tsv`.
- `savetest.sh` (Neo), `mandytest.sh` (Mandy) and `sandbartest.sh` (SandBar) start the game with the tests' own
  saves: the prison cell, hands off, Enter pressed every 5 s from 15 to 150 s to get through the menus.
  `sandbartest.sh` gives SandBar a settings home, a data folder (a copy of the tests' saves) and a shader cache of its
  own, because it writes into its home and deletes a shader cache another translator made when the cache is not
  named; it refuses any other cache.
- `benchsum.py <run> [--md] [--tsv] [--selftest]`: the summary.

Scenes and each build's options (all three on the same save, the same Enter presses):

| Scene | Neo | SandBar | Mandy |
|---|---|---|---|
| stand1440, 270 s | `--res 1440 --dlss performance --native-mouse --keys pc` | `--res 1440 --dlss performance --no-framegen-ready` with keyboard and mouse on (`VICTORY_MNK=1`) | its launcher's settings: Series X, 2560x1440, the title's own upscaler from render scale 0.75, no DLSS; every frame's time written (`LEONIDA_FRAME_TIMES`) |
| stand4k, 270 s | as stand1440 with `--res 4k` | as stand1440 with `--res 4k` | not available: a 3840x2160 output stops at the title's breakpoint (`0x80000003`) |
| stand1440c8, 270 s | stand1440 on the first die's 8 cores (`pin.sh FFFF`), a stand-in for an 8-core part | the same | the same |
| walk, 262 s | `turn.sh` with its walk: frame generation 2x (FSR), memory stack off; from 165 s the mouse and keys walk and turn in the cell | the same steps, driven by `bench.sh` itself; SandBar's memory stack as shipped | not available: no native mouse aiming, so the same mouse counts do not turn the same angle |

Every SandBar run also has `VICTORY_CARD_POOLS_POPUP=0` (no message box if its card pools cannot be made),
`VICTORY_MOUSE_CAPTURE=0` (as every Neo run has), `VICTORY_MFG_UNLOCKER=0` (Neo's runs have it only in the walk; it
concerns frame generation, which is off in the standing scenes) and `VICTORY_ADVISOR_FIRST=0`: without it SandBar
shows an explainer over the picture for the first minute of a new build's first start and writes a mark for it into
the user's own settings folder, outside the run's home.

The command per row is `bash bench.sh neo=neo97 stand1440 <run>`, `bash bench.sh sandbar=sandbar-e8d65e5a stand1440
<run>` or `bash bench.sh mandy stand1440 <run>`, with the scene changed; `bash bench.sh --dry ...` prints the full
command.

### The window: the same span of the scene for every build

In this save the first world frames are a cutscene: from the first frame drawn with over 1,000 draws, it runs 60 to
66 s (every Neo and Mandy run of 1 and 2 December, at 1440 and 4K, with 8 or 16 cores), with 1,000 to 6,000 draws a
frame and frame rates from 15 to 45; the cell follows, steady at about 4,700 to 5,000 draws a frame. The window of a
standing run is therefore **the 90 seconds from 70 s after the first world reading** (t0 + 70 < t <= t0 + 160), for
every build: the same span of the scene, whatever a build's load time was. A standing run lasts 270 s. Times are
counted from the log's first line, which comes 1 to 23 s after the start (32 s at a new build's first start), and the
log covers 248 to 270 s of the 270: the window closes for a world drawn up to about 85 s after the log's first line.
In the runs of 2 December the world was drawn at 57 to 69 s and the log ran 22 to 49 s past the window's end; a run
that ends before its window closes is not valid. The scripted Enter presses (to 150 s) still fall in the first part of
the window, the same for every build.

An earlier rule (leave out the first 6 world readings, about 30 s, and take the rest) put the last half minute of
the cutscene into the window. Read again with the new rule, eight runs of Neo and Mandy give medians within 0.3
frames a second of the old ones (Neo from 0.2 lower to 0.3 higher, Mandy from 0.3 lower to 0.2 higher), a 25th
percentile 0 to 1.5 higher, and far fewer frames over 50 ms (Neo, 8 cores: 165 of 4,647 frames with the old window,
11 of 3,088 with the new): most of the long frames were the cutscene's.

A walk takes the readings from its first step to 5 s after its last ("done" in `steps.txt`).

### The columns (`benchsum.py`)

- **World frame rate**: the 5-second frame-rate lines with 1,000 to 9,999 draws a frame, in the window. Median and
  25th percentile (inclusive method), the number of readings, the median draws a frame, and when the world was first
  drawn (seconds after the log's first line).
- **Frames over 50 ms**, over 100 ms and the longest, in the same window: Neo and SandBar from their once-a-second
  frame-time lines; Mandy from every frame's time (its own lines only count frames over 100 ms).
- **Card**: the median of the layer's once-a-second "the card's clock per frame" line: how long nothing of ours was
  queued on the card, and how long the submitting thread stood waiting for it. Beside it, `nvidia-smi`'s busy share,
  the one measure that is the same instrument for all three builds.
- **Memory**: the game's highest working set and the PC's lowest free memory (sampled about every 6 s), whether the
  memory guard stopped it, the card's highest memory in use.
- **First-chance**: how many first-chance exceptions the log reports, and their codes and addresses.

A run is marked not valid when it did not last to its timeout, the memory guard stopped it, the PC's free memory fell
under 2,500 MB at any sample, its window had not closed when it ended, a standing run has fewer than 15 readings in
its window (18 expected) or a window that is not the cell (median draws a frame outside 4,400 to 5,500), a shader
preload ran inside it, a DLSS scene found no NVIDIA files, or a walk's window was not in front, its steps did not
finish or it has under half the readings its steps should give.

The memory guard stops the game when the PC's free memory falls under 1,500 MB, for every build. SandBar's second
start was run with the line at 600 MB, because its first was stopped at 1,500 MB at the title screen; the free memory
then fell from 2,435 to 210 MB between two samples, so a lower line protects nothing and the runner's line is 1,500
again. The 2,500 MB line for a valid run is a chosen margin above the guard, not a measured limit: Neo's runs here
had 3,701 to 4,894 MB free at their lowest and Mandy's 16,631 to 17,082 MB. `bench.sh`'s check before a run (30 GB
free) does not ensure that margin for Neo, whose working set peaks at 40.1 to 41.2 GB; the lowest free memory of each
run is in the table for that reason.

## SandBar's preparation and the check of the harness

- **Preload** (`play --preload` with the stand1440 options, through `bench.sh`, run `sb_prep`): 25,789 shaders
  translated in 57 s (196 do not translate), the preload done in 1.0 min; the pipeline book was still empty, so no
  pipelines were made from it. The shader cache (`cache-sandbar`) holds 1.3 GB after it.
- **The game after it**: DLSS Super Resolution loaded from the same NVIDIA files Neo uses (frame generation off), the
  card pools made, the adapter line an RTX 3090 Ti as in Neo's. The game was stopped by the memory guard (1,500 MB)
  at the title screen: the working set had grown to 41,419 MB and the PC's free memory fell to 755 MB.
- **Smoke run** (`SECS=180 bash bench.sh sandbar=sandbar-e8d65e5a stand1440 sb_smoke`, guard 600 MB): the same, a
  little later: during the world's load (10 draws a frame, 4 frames a second) the working set grew by about 3.8 GB
  every 6 s to 42,156 MB, the free memory fell from 2,435 to 210 MB in 6 s, and the guard stopped it. No first-chance
  exception, no "No NVIDIA files" line, nothing written outside its own folders.
- Neo's working set in the harness check that night (`bp_smoke_n1440`) grew to about 40,100 MB and stopped there with
  about 2,200 MB of the PC's memory still free. SandBar's README gives 18.5 GB of RAM for its own scene (RTX 3080
  10 GB, Ryzen 9 7900X3D; it does not say how much RAM that PC has), names 32 GB as the least it needs, and its
  notes include a PC like this one (Ryzen 9 9950X3D, 64 GB). Why its working set went past 41 GB here was not looked
  into.

**Decision: SandBar was not measured that night, and was not started a third time.** The harness's own guard stopped
it twice: at the title screen with a working set of 41.4 GB (free memory 755 MB, guard at 1,500 MB), and during the
world's load with 42.2 GB and still rising by about 3.8 GB every 6 s (free memory 210 MB, guard at 600 MB). Where the
working set levels is therefore not known, and nothing here shows that this PC cannot run SandBar: the starts had 38
to 42 GB free, the PC had 48 to 49 GB for the game on 30 November, and SandBar's own notes measure on a 64 GB PC.
Not tried: a start with more of the PC's memory freed, a start without the guard (it might page; that was not
tested), and the one retry the plan allowed with SandBar's memory model off (`VICTORY_CARD_POOLS=0`). Leaving it
there was a decision about the night's time and about not taking the PC to its last 200 MB of memory again. SandBar's
ideas (card pools mapped for the CPU, one write-watch sweep and one batched upload a submission, descriptor heaps
tracked by hooks, the title a frame ahead) are judged by porting them into Neo behind switches, off by default, and
measuring each with this bench against Neo with the switch off. `sandbartest.sh` and the SandBar column of `bench.sh`
stay in `victory-tools` for a later try.

So **the harness runs Neo and Mandy; it starts SandBar, but there is no SandBar row yet.**
For Neo: one short check of the harness, 150 s (`bp_smoke_n1440`): it started, drew the world from 64 s and ran to its
timeout with no first-chance exception, peak working set 40,124 MB, the card's memory in use at most 15,251 MB; not
valid by design (it ends before its window closes).

## The table

World frame rate in the window, median (25th percentile), and the run. The `bp_` runs are the queue of 04:18 to
04:56; the `fj_` runs were taken after it (04:59 to 05:14) as a check of the table, with the same commands. Single
runs except where two or three are given.

| Scene | Neo (9ad502e1) | SandBar (e8d65e5a) | Mandy (99a29d10e) |
|---|---|---|---|
| stand1440 | 35.6 (35.32) `bp_n1440a`; 36.8 (36.25) `bp_n1440b`; 36.2 (35.60) `fj_n1440` | not measured (the memory guard stopped both starts before the world) | 33.9 (33.20) `bp_m1440`; 35.7 (34.88) `fj_m1440` |
| stand4k | 30.3 (29.83) `bp_n4k`; 30.6 (30.40) `fj_n4k` | not measured | not available: `bp_m4k` (60 s, for the record) ended with exit 3 after one first-chance exception `0x80000003` at +0x2219650, the title's breakpoint, before any world frame |
| stand1440c8 | 34.4 (34.30) `bp_n8c` | not measured | 35.4 (35.20) `bp_m8c` |
| walk | 31.4 (30.62), whole run 31.2 `bp_nwalk` | not measured | not available |

Every column, from `python benchsum.py --md` (one row per run; every run lasted to its timeout, no memory guard, no
first-chance exception except Mandy's 4K record, the walk's window in front at every step):

| Run | Build | Scene | fps median | p25 | Readings | Draws a frame | World at (s) | Over 50 ms (per 1,000 frames) | Over 100 ms | Longest (ms) | Card idle / submit wait (ms) | nvidia-smi busy | Peak working set (MB) | Lowest free memory (MB) | Card memory (MB) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bp_n1440a | Neo | stand1440 | 35.6 | 35.32 | 18 | 4,818 | 69 | 0 (0.0 of 3,240) | 0 | 46.7 | 1.7 / 0.0 | 94 % | 40,566 | 3,964 | 15,916 |
| bp_n1440b | Neo | stand1440 | 36.8 | 36.25 | 18 | 4,833 | 61 | 0 (0.0 of 3,316) | 0 | 45.9 | 1.1 / 0.0 | 96 % | 40,634 | 4,894 | 16,012 |
| fj_n1440 | Neo | stand1440 | 36.2 | 35.60 | 18 | 4,802 | 57 | 0 (0.0 of 3,240) | 0 | 45.3 | 1.5 / 0.0 | 95 % | 41,210 | 4,129 | 15,851 |
| bp_m1440 | Mandy | stand1440 | 33.9 | 33.20 | 18 | 4,812 | 60 | 1 (0.3 of 3,034) | 0 | 53.4 | 1.6 / 0.0 | 96 % | 30,195 | 16,631 | 13,477 |
| fj_m1440 | Mandy | stand1440 | 35.7 | 34.88 | 18 | 4,830 | 63 | 23 (7.2 of 3,190) | 0 | 58.3 | 0.3 / 1.1 | 99 % | 29,612 | 17,082 | 13,412 |
| bp_n4k | Neo | stand4k | 30.3 | 29.83 | 18 | 4,843 | 66 | 67 (24.8 of 2,698) | 0 | 70.7 | 0.2 / 2.5 | 99 % | 40,966 | 3,701 | 17,687 |
| fj_n4k | Neo | stand4k | 30.6 | 30.40 | 18 | 4,824 | 66 | 103 (37.7 of 2,735) | 0 | 73.2 | 0.2 / 2.2 | 99 % | 40,832 | 4,300 | 17,365 |
| bp_n8c | Neo | stand1440c8 | 34.4 | 34.30 | 18 | 4,813 | 62 | 18 (5.8 of 3,092) | 0 | 56.3 | 2.9 / 0.0 | 90 % | 41,122 | 3,894 | 15,871 |
| bp_m8c | Mandy | stand1440c8 | 35.4 | 35.20 | 17 | 4,856 | 63 | 22 (6.9 of 3,181) | 1 | 391.9 | 0.3 / 0.5 | 99 % | 29,907 | 16,924 | 13,269 |
| bp_nwalk | Neo | walk | 31.4 | 30.62 | 12 | 5,654 | 60 | 55 (28.8 of 1,907) | 1 | 144.0 | 0.7 / 0.5 | 96 % | 41,042 | 3,768 | 17,786 |

Read with the spread below: **these runs show no difference in frame rate between Neo and Mandy at 1440.** On all 16
cores Neo's three runs span 35.6 to 36.8 and Mandy's two are 33.9 and 35.7: the ranges overlap, and Mandy's two runs
of the same exe are further apart (1.8) than Neo's middle run is from Mandy's better one (0.5). Mandy's first run had
the card idle 1.6 ms a frame and came out below its own 8-core run; its second had the card idle 0.3 ms, as its 8-core
run and its runs of 1 December (35.0, `mandyC1a`) did. On 8 cores Mandy was ahead by 1.0 in single runs, inside the
spread. What the table does show beyond the spread is memory: Mandy's working set is about 10 to 12 GB smaller than
Neo's and its card memory about 2.5 GB smaller. Neo's runs left 3.7 to 4.9 GB of the PC's memory free at their
lowest.

### VICTORY_MEMORY_SAVER beside main (2 December)

"Neo" is neo/main c85b5fd2; "Neo 3700d591" is the saver's code with the switch off or on ("saver" is
`--set VICTORY_MEMORY_SAVER=1`); "8 GB textures" is `--set VICTORY_TEXTURE_POOL=0 --set VICTORY_TEXTURE_MAX=1024`.
The `j5_*L` runs lasted 480 s; their window is the same.

| Run | Build | Scene | fps median | p25 | Readings | Draws a frame | World at (s) | Over 50 ms (per 1,000 frames) | Over 100 ms | Longest (ms) | Card idle / submit wait (ms) | nvidia-smi busy | Peak working set (MB) | Lowest free memory (MB) | Card memory (MB) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| j4_m1440 | Neo | stand1440 | 36.5 | 36.20 | 18 | 4,885 | 61 | 0 (0.0 of 3,271) | 0 | 45.7 | 1.4 / 0.0 | 95 % | 41,130 | 3,875 | 16,215 |
| j5_m1440L | Neo | stand1440 | 36.3 | 35.75 | 18 | 4,856 | 108 | 0 (0.0 of 3,251) | 0 | 49.8 | 1.0 / 0.0 | 97 % | 40,629 | 4,084 | 15,927 |
| j5_m1440L2 | Neo | stand1440 | 36.6 | 36.32 | 18 | 4,894 | 66 | 0 (0.0 of 3,271) | 0 | 48.8 | 1.0 / 0.0 | 95 % | 41,633 | 3,293 | 15,658 |
| j4_off1440 | Neo 3700d591, saver off | stand1440 | 36.5 | 35.90 | 18 | 4,924 | 57 | 1 (0.3 of 3,292) | 0 | 50.4 | 1.0 / 0.0 | 96 % | 41,437 | 3,879 | 16,130 |
| j4_on1440 | Neo 3700d591, saver | stand1440 | 35.7 | 34.97 | 18 | 4,886 | 57 | 0 (0.0 of 3,206) | 0 | 49.5 | 1.6 / 0.0 | 92 % | 30,595 | 14,624 | 16,592 |
| j5_on1440L | Neo 3700d591, saver | stand1440 | 35.2 | 34.25 | 18 | 4,884 | 58 | 1 (0.3 of 3,175) | 0 | 54.3 | 1.7 / 0.0 | 94 % | 29,720 | 14,645 | 16,637 |
| j5_on1440L2 | Neo 3700d591, saver | stand1440 | 35.8 | 34.80 | 18 | 4,838 | 61 | 2 (0.6 of 3,191) | 0 | 52.0 | 1.6 / 0.0 | 92 % | 30,022 | 14,306 | 16,514 |
| j4_m4k | Neo | stand4k | 30.5 | 30.30 | 18 | 4,880 | 64 | 116 (42.2 of 2,748) | 0 | 72.1 | 0.2 / 1.6 | 99 % | 41,168 | 4,098 | 17,603 |
| j4_m4k2 | Neo | stand4k | 30.4 | 30.00 | 18 | 4,815 | 66 | 101 (37.4 of 2,704) | 0 | 71.2 | 0.2 / 1.3 | 99 % | 41,010 | 4,002 | 17,569 |
| j4_off4k | Neo 3700d591, saver off | stand4k | 30.5 | 30.30 | 18 | 4,844 | 58 | 116 (42.4 of 2,735) | 0 | 67.1 | 0.3 / 1.9 | 99 % | 41,369 | 3,949 | 17,320 |
| j4_on4k | Neo 3700d591, saver | stand4k | 30.4 | 30.10 | 18 | 4,832 | 59 | 125 (45.8 of 2,730) | 0 | 77.2 | 0.3 / 1.6 | 99 % | 30,132 | 14,992 | 18,439 |
| j4_on4k2 | Neo 3700d591, saver | stand4k | 30.5 | 29.90 | 18 | 4,867 | 57 | 126 (46.1 of 2,732) | 0 | 70.0 | 0.2 / 1.7 | 99 % | 30,564 | 14,196 | 17,791 |
| j4_t8_off | Neo 3700d591, 8 GB textures | stand1440 | 37.2 | 36.52 | 18 | 4,842 | 66 | 2 (0.6 of 3,325) | 0 | 51.1 | 0.8 / 0.0 | 99 % | 40,605 | 4,256 | 13,858 |
| j5_t8_off2 | Neo 3700d591, 8 GB textures | stand1440 | 36.7 | 36.00 | 18 | 4,848 | 66 | 1 (0.3 of 3,291) | 0 | 54.4 | 0.6 / 0.0 | 97 % | 40,472 | 4,115 | 13,909 |
| j4_t8_on | Neo 3700d591, 8 GB textures, saver | stand1440 | 36.0 | 35.02 | 18 | 4,912 | 58 | 7 (2.2 of 3,245) | 2 | 118.0 | 1.1 / 0.0 | 95 % | 30,155 | 14,536 | 13,701 |
| j5_t8_on2 | Neo 3700d591, 8 GB textures, saver | stand1440 | 36.7 | 35.62 | 18 | 4,846 | 59 | 10 (3.1 of 3,238) | 0 | 89.5 | 0.6 / 0.0 | 96 % | 29,931 | 14,294 | 13,707 |

With the saver the peak working set is 10.5 to 11 GB lower (Mandy's 29.6-30.2 GB) and the lowest free memory about
10 GB higher. The frame rate at 1440 is about 1.0 lower in the window (35.2-35.8 against 36.3-36.7); from 180 to 350 s
after the world it was 36.9 and 36.8 against main's 36.9 and 36.9. 4K is the same. At 1440 peak commit was 1.3 to
2.8 GB higher in the first six minutes and equal again at 480 s. Pictures were within main's own run-to-run difference.

### Earlier runs read the same way (for reference only)

These are runs taken by hand on 30 November to 2 December, on earlier Neo builds than 9ad502e1, read again with
`benchsum.py` and the window above. They show what the columns look like and roughly where the rows should land; they
are not the table. Single runs each: the standing runs 240 s long, the walk 262 s.

| Run | Build | Scene | World fps median | p25 | Over 50 ms (per 1,000 frames) | Card idle / submit wait (ms) | Peak working set (MB) |
|---|---|---|---|---|---|---|---|
| neoC1a | Neo, 1 December | 1440 DLSS performance | 36.2 | 35.82 | 1 (0.3) | 0.6 / 0.1 | 40,164 |
| mandyC1a | Mandy 99a29d10e | its 1440 settings | 35.0 | 34.32 | not recorded (0 over 100 ms) | 0.4 / 0.7 | 30,057 |
| neo8b | Neo, 1 December | 1440 DLSS performance, 8 cores | 34.5 | 34.15 | 11 (3.6) | 2.0 / 0.0 | 40,812 |
| mandy8b | Mandy 99a29d10e | its 1440 settings, 8 cores | 35.3 | 34.90 | not recorded (1 over 100 ms) | 0.3 / 0.6 | 30,224 |
| r5_k | Neo, 2 December, DLSS model K | 4K DLSS performance | 29.9 | 29.75 | 117 (43.5) | 0.2 / 1.8 | 40,495 |
| v3 | Neo, 30 November | walk | 29.8 (whole run 29.5) | 29.20 | 53 (28.4) | 0.5 / 0.6 | 41,587 |

## Run-to-run spread

Runs of the same exe with the same command:

- Neo stand1440, three runs within 45 minutes: medians 35.6, 36.8 and 36.2 (1.2 from lowest to highest), 25th
  percentiles 35.32, 36.25 and 35.60 (0.93), no frame over 50 ms in any, card idle 1.7, 1.1 and 1.5 ms, peak working
  set 40,566, 40,634 and 41,210 MB.
- Mandy stand1440, two runs 40 minutes apart: medians 33.9 and 35.7 (1.8 apart), 25th percentiles 33.20 and 34.88,
  frames over 50 ms 1 and 23 of about 3,100, card idle 1.6 and 0.3 ms.
- Neo stand4k, two runs 40 minutes apart: medians 30.3 and 30.6 (0.3 apart), 25th percentiles 29.83 and 30.40; frames
  over 50 ms 67 and 103 (24.8 and 37.7 per 1,000). At 30 frames a second a frame is 33 ms, so the count over 50 ms
  moves by half between two runs: at 4K only a change of that count by well over half is a change.

Earlier work on this PC found 0.4 to 1 frame a second between two runs of one build; these pairs are wider. So
**differences under about 2 frames a second between single runs are not differences**, and a change smaller than
that needs several runs on each side. No SandBar pair exists (not measured), and the 8-core and walk cells are single
runs.

### Pictures (numbers only)

`picdiff.py` (mean of the last 4 screenshots, 8 x 6 parts, mean absolute difference out of 255):

- Neo against Neo at 1440, the three pairs of `bp_n1440a`, `bp_n1440b` and `fj_n1440`: 2.02, 1.82 and 1.85, no part
  over 6 levels in any. This is the noise floor for later items: about 2, no part over 6.
- Neo against Neo at 4K (`bp_n4k`, `fj_n4k`): 1.49, no part over 6.
- Neo 1440 on 16 against 8 cores (`bp_n1440b`, `bp_n8c`): 1.16, no part over 6.
- Mandy against Mandy (`bp_m1440`, `fj_m1440`): 2.64, 3 parts over 6, none over 15; on 16 against 8 cores
  (`bp_m1440`, `bp_m8c`): 2.88, 5 parts over 6, none over 15.
- Mandy against Neo (`bp_n1440a`, `bp_m1440`): 8.86, 30 of 48 parts over 6, 1 over 15; (`fj_n1440`, `fj_m1440`):
  8.51, 29 of 48 over 6, none over 15. Mandy's picture is darker on the whole (mean 67.3 to 67.7 against 74.8 to
  75.0). Data, not a pass or fail: Mandy runs the title's own upscaler, not DLSS.

`piccmp.py` against `bp_n1440a` over all 13 screenshots in common also counts the first ones, taken during the
load and the cutscene, whose timing differs by run: Neo against Neo 20.9 levels a part on average, Mandy 48.5, Neo
4K 47.1, Neo 8 cores 44.6, Mandy 8 cores 54.8. The last 4 screenshots (`picdiff.py` above) are the comparable ones.

## What is not like for like

- Mandy runs without DLSS (the title's own upscaler), with no 4K output and no walk, and its build has diagnostics
  in it.

For a SandBar row, once there is one, these would also hold:

- Neo uses DLSS model K on RTX 20 and 30 cards (about 1.7 ms a frame cheaper at 4K than NVIDIA's default); SandBar
  uses NVIDIA's default model.
- In the walk, frame generation is on for both, and the memory stack is off for Neo only (as `cell.sh` runs it);
  SandBar's mouse sensitivity is its own, so its turns may not be the same angles.
- SandBar commits much more memory by its own account (about 50 GB) and moves some of it to the card: the working
  set is not commit, so the card's memory in use is printed beside it.
- SandBar does not turn off the NVIDIA driver's background work as Neo does; a load stop of half a minute is SandBar as
  shipped and shows in "world at" and in the frames over 50 ms.

## Not measured

- SandBar: no row. It was not started again after the guard's two stops, and its second preload (pipelines from its
  book) was not run either. Its five timed runs of the plan (1440 twice, 4K, walk, 8 cores) were not run. Also not
  tried: a start with about 48 GB of the PC's memory free (as on 30 November), a start with the guard off, and the
  plan's one retry with its memory model off (`VICTORY_CARD_POOLS=0`). Where its working set levels on this PC is
  not known.
- A second run of the 8-core cells (Neo and Mandy) and of the walk: single runs, so the 8-core difference of 1.0 is
  not a finding.
- The sentence above about eight earlier runs read with the old and the new window was not checked again when the
  table was checked; the table itself was (every row reproduces from the logs with `benchsum.py`).
- Mandy's walk (no native mouse aiming) and Mandy at 4K (the title's breakpoint; recorded, not measured).
- Timing on the card per command (no diagnostics build was run in this queue).
