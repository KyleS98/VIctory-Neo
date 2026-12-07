# Memory: what the game takes, what a PC needs, and what Neo does about it

30 November 2026. Test PC: Ryzen 9 9950X3D, RTX 3090 Ti (24 GB), 64 GB of RAM,
Windows 11, a page file of 60 GB.

The console this title was made for has 16 GB for everything. On the test PC
the game process held 40 GB in memory. This page says where that was, what was
done about it, what a smaller PC needs, and how each number was measured.

A **stand-in** below is the test PC made smaller: a card's budget set by a
switch (`VICTORY_VRAM_BUDGET_MB`), or most of the RAM locked away by another
program so that Windows cannot use it. A stand-in is not the real thing. Where
the owner of the real thing measured, it says so.

## In short

| | What was measured | On what |
|---|---|---|
| **A card with 8 GB** | Stays under its budget: 6.3 GB in use where it was 7.4 GB (358 MB over) | stand-in |
| | 5.1 of 8 GB in use; 11 to 17 frames a second in chapter 1 (Series S, DLSS Quality) | RTX 4060 Ti, by its owner ([issue 26](https://github.com/VIctory-Neo/VIctory-Neo/issues/26)) |
| | 16 to 18 frames a second in chapter 1 (Series S, 720p) | Radeon RX 6600, by its owner ([issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10)) |
| **A PC with 32 GB** | The heaviest settings (Series X at 2560x1440, DLSS Performance, frame generation) at 32 to 33 frames a second, the same as with 64 GB | stand-in, 26 GB free at the start |
| **A PC with 16 GB** | The Series S profile at 37 to 38 frames a second through the opening and the cell, the same as with 64 GB; free memory went down to 144 MB | stand-in, 12 to 13 GB free at the start, with a page file of 60 GB |
| | Ran out of *commit* after 1 to 3 minutes of chapter 1, with a page file of 24 GB | 16 GB PC, by its owner (issue 26) |
| | With a fixed page file of 32 GB commit held, and the runs still ended after 2.5 to 3 minutes: the memory the card shares with the PC passed Windows' budget for it (7,111 MB, half of the PC's), 4,876 MB of it in 803 windows of title memory of 6 MiB each | the same PC, by its owner (issue 26, 30 November) |
| | The Series X profile does not fit | stand-in |
| **In memory while it plays** | 6 to 16 GB once a scene has loaded, where it was 40 GB; still up to 40 GB while the world loads | test PC |
| **The title's own memory** | About 11 GB, as on the console | test PC |

## What a PC needs

- **Graphics card.** 8 GB works on the Series S profile. `victory play` asks
  the card for its memory and starts a card under 9 GB with settings of its
  own (below). Frame generation takes 1.5 to 2 GB of the card: leave it off on
  such a card first.
- **RAM.** 32 GB for the Series X profile. **16 GB does not run yet**, on
  either profile: the stand-in above could not show why, a real 16 GB PC
  did. Windows gives the memory a graphics card shares with the PC a budget
  of half the PC's memory, 7.1 GB of 16, and the layer's copies of title
  memory for the card come to more than that: about 4.9 GB of it are the
  6 MiB windows over the title's streaming pool, kept by buffer views that
  shaders pick by index (so that none can be let go for not being drawn).
  Over the budget, Windows refuses new buffers, and the run ends. A finer
  grid for the windows and windows in place were both measured on
  30 November and do not help (`docs/neo-changes.md`, item 29). From
  2 December a PC of 16 GB with a card of 12 GB or more keeps up to 3 GB of
  those windows in the card's own memory on the Series S profile, where the
  card has Resizable BAR: on a stand-in the shared memory's peak was 7.2 to
  8.6 GB against 10.0 to 10.6 (item 52).
- **Page file.** What counts is *commit*: RAM plus page file. The process
  commits 25 GB on the Series S profile and 33 GB on Series X (to 40 GB at
  2560x1440 with frame generation), and the rest of the PC wants 8 to 20 GB
  beside it. On a 16 GB PC that means a page file of 32 GB or more: with
  24 GB a real one ran out of commit (issue 26); with a fixed 32 GB its
  commit held (the PC's room for it never went under 12.9 GB). What ended
  its runs then is the point above, not commit.
  "System managed size" works if the disk has the room for it to grow.
  A PC of 32 GB is not safe by its RAM alone: one with a page file of under
  10 GB (a commit limit of 42 GB) stood still as the world loaded and
  closed, three runs of three, each with 313 to 980 MB of commit left and
  8.1 to 9.5 GB of RAM free (issue 38; the figures are the log's own
  pressure lines). The hand-back cannot help there: it gives back RAM, and
  commit stays. From 1 December the start says so, on the console and in
  the log (`memory` ... "Windows can give the game N GB more"), when less
  commit is left than 35 GB on the Series S profile or 46 GB on Series X
  (32 and 40 until 2 December: the PC's commit was measured to rise by up
  to 33.6 and 44.7 GB, item 52), and names the page file that would do.
- **Disk.** The display driver keeps what it compiled for this title in its
  own cache: about 41 GB of 57 GB in NVIDIA's `DXCache` folder on the test PC
  after a preload.

## Where the 40 GB were

Read from outside the process (`VirtualQueryEx`, `QueryWorkingSetEx`) and from
the diagnostics build's memory lines, at 2560x1440 with frame generation:

| What | In memory |
|---|---|
| The display driver's shader cache files, mapped by it (`*.nvph`: one of 16 GB, one of 4 GB) | 13.1 GB |
| The PC's memory shared with the card: copies of windows of title memory 5.4 GB (of which 2.1 GB was ever asked for), the lists' scratch memory 1.0 GB, upload blocks, staging | 9.9 GB |
| The process heap (the title's threads and the drivers) | 3.2 GB |
| The layer's own allocations (1.35 GB alive in 3.0 GB committed) | 3.0 GB |
| The title's heaps, and its pages | 2.3 GB + 2.3 GB |

The title itself is about 11 GB committed (heaps 5 GB, page pool 6 GB). A PC
needs a second copy of what the card reads, because its card has memory of its
own where the console's reads the title's memory in place: the textures on the
card (9 GB of its 14) and 6 GB of RAM shared with it for buffers. The rest is
neither, and most of the whole is never touched again once it is there.

## What Neo does

Points 1 to 3 are **on by default on every PC**. `victory play --keep-memory`
(or `VICTORY_LOW_MEMORY=0`) turns them off, and the log's first lines say which
it is. For a day (30 November) they were on by themselves only where less than
48 GB was installed. That was taken back: the session that stood still for 17
seconds (point 2) was on the test PC of 64 GB with other programs open, so what
counts is the memory free at the time, which both lines go by, not the memory
installed. Their one known risk: taking memory out of the process at the wrong
moment made a stall of the display driver's more likely (below), which point 3
is there to avoid.

1. **Hands back what the game does not touch** (30 November). Whenever the
   process holds more than two fifths of the PC's memory (6 GB at least, 20 GB
   at most), the part it does not touch is handed back to Windows, on a thread
   of its own. Emptied once, a working set of 40.0 GB was 2.3 GB, and 3.8 GB half
   a minute later with the game running on; in play it then holds 6 to 16 GB. In
   the ten seconds after a hand-back in the cell there were 2 to 6 frames over
   50 ms, where the ten seconds before had 9 to 17 (the camera was swinging in
   both). In real play it has a price all the same: futurepro62 ported the
   hand-back to another tree and measured a mission of 34 minutes on a PC of
   32 GB (issue 39): twelve hand-backs, the working set from 13 to 20 GB down
   to 2 to 3 GB each time in about two seconds, free memory higher than
   without it (5.0 GB at the median against 3.7 to 4.2), and in the ten
   seconds around a hand-back 52 frames over 100 ms a minute against 35
   elsewhere, the two longest frames of the session among them. Eight of the
   twelve were for size, not for shortage: whether two fifths is too eager
   a line for 32 GB is open (`VICTORY_TRIM_SET_MB` moves it).
   A minimum working set pinned on the process (`SetProcessWorkingSetSizeEx`,
   as some launchers do to "keep the game in RAM") and the hand-back cannot
   both be on: the floor wins, and nothing is handed back below it. Neo sets
   no such floor.
2. **Does the same at once when the PC runs short** (29 November): below a
   tenth of the PC's memory free, 3 GB at least and 8 GB at most. On the 32 GB
   stand-in free memory fell to 263 MB while the world loaded; one hand-back
   later the process was at 5.5 GB and the run went on at 33 frames a second.
   Before this, a play session on the test PC with other programs open ran
   down to 2.6 GB free and stood still for 17 seconds.
   From 1 December a thread of its own makes this look once a second while
   nothing is submitted. Until then the look was made by the submissions'
   sweep, and the world's load can go half a minute without a submission:
   that is when the memory runs out. In a start that translated every
   shader anew while the world loaded, `main` handed back at 922 MB free
   (a frame happened to be submitted) and ran the cell at 21.5 frames a
   second for the rest of the run; an earlier such run reached 281 MB and
   was stopped. With the thread the hand-back came at 1,958 and 1,734 MB
   free, where the rule allows it at once, and both runs went on at 33.5.
3. **Waits for the display driver.** Nothing is taken out of the process
   while pipelines are being made: for its size only after a minute without
   one, when short after ten seconds, or at once below a third of the line.
   Why is in "A launch that stands still" below. The price: while the world
   loads and for the first minutes after, the process still rises to what it
   held before (40 GB on the test PC), and is handed back once that is over.
   In a run of four and a half minutes from the start of the game that was
   at the very end.
4. **Starts cards under 9 GB with settings of their own** (30 November):
   textures as allocations of their own (blocks of 64 MiB kept 1.4 to 1.7 GB
   free inside them), idle textures let go although a slot still shows them,
   the lists' allocators renewed, 256 MB kept back for render targets on
   Series S and 768 MB on Series X where it was 3,072 MB, and 94 % of the
   budget for textures where frame generation is off. Found switch by switch
   on a real RX 6600 by its owner (issue 10). `--card-mb <MB>` gives the card's
   memory in place of what is found.
5. **Can take the driver's cache files out by themselves**
   (`VICTORY_CACHE_FILES=1`, off unless asked for): 13 GB of unchanged file
   pages, free at once. Off by default until more runs have been made with it.
   From 1 December the log says when it is armed (the first pass comes after
   90 s, and only after a minute without a pipeline made or loaded) and, once,
   when a pass ran and found no such file, so that a log with no pass's line
   can be read (futurepro62 could not tell the two apart, issue 39).

Switches: `VICTORY_LOW_MEMORY=0` (points 1 to 3 off; `--keep-memory`),
`VICTORY_TRIM=0` (no hand-back at all), `VICTORY_TRIM_MB=<n>` (the line of free
memory) and `VICTORY_TRIM_SET_MB=<n>` or `auto` (the size); the last two are an
ask of their own with the rest off.

### Measured in real play on a PC of 32 GB (futurepro62, issue 39)

The hand-back ported to another tree (trustno1-coder/VIctory-NVIDIA's line)
and measured there by futurepro62, whose tables these are, quoted with
leave: an RTX 5070 Ti 16 GB, a Ryzen 7 9800X3D, 31 GB of RAM, Series X at
3840x2160 from a 1920x1080 scene, DLSS frame generation 4x. Twelve
hand-backs in a mission of 34 minutes:

| Time | Why | Working set | Free afterwards | Took |
|---|---|---|---|---|
| 0:01 | 2,336 MB free | 19,688 → 2,448 MB | 4,035 MB | 2.1 s |
| 0:08 | 3,078 MB free | 14,510 → 2,534 MB | 4,304 MB | 1.9 s |
| 0:10–0:31 | over 12,743 MB held (8 times) | 13,096–15,814 → 1,724–3,062 MB | 4,968–7,606 MB | 1.8–2.0 s |
| 0:22, 0:27 | 3,044 and 2,527 MB free | 17,812 → 2,948 and 15,061 → 3,369 MB | 4,163 and 3,939 MB | 1.9 and 1.7 s |

Against the same build's earlier sessions on that PC without the hand-back
(and with a minimum working set of 14 GB pinned, which had to go for the
hand-back to act):

| | 14-min free drive | 33-min mission | 34-min mission, hand-back |
|---|---|---|---|
| Real fps (game frames, before frame generation) | 17.7 | 17.3 | **19.1** |
| Seconds averaging 20 fps or more | 31 % | 25 % | **49 %** |
| Frames over 100 ms | 52 a min | 42 a min | **36 a min** |
| Free RAM, median / lowest | 3.7 / 2.0 GB | 4.2 / 2.0 GB | **5.0 / 2.6 GB** |
| Game working set, median | 20.1 GB | 18.2 GB | **11.7 GB** |
| Private bytes, peak | 31.7 GB | 33.2 GB | 34.6 GB |
| Page file in use, peak | 2,052 MB | 2,546 MB | 2,152 MB |

Their own cautions: one session with the hand-back, the comparison sessions
were other content, and a switch that can lift the frame rate by itself was
new in that run, so the frame rate's gain is not all the hand-back's; the
working set and the free memory are. Commit did not move (private bytes
peaked as before), as here. The price is in point 1 above: 52 frames over
100 ms a minute in the ten seconds around a hand-back against 35 elsewhere.

On the size line (two fifths of the PC, 12,743 MB there), from their two
shorter sessions of 1 December: with the line out of the way
(`VICTORY_TRIM_SET_MB=24000`, or 18,000) there was one hand-back, for
shortage, where there had been a dozen, free memory stayed above the
shortage line (lowest 2.3 and 3.3 GB), and the working set's median was
14.6 GB against 11.8. A longer run on the same route is theirs to come; the
default is not changed on four and fourteen minutes.

## What the log says about it

Every five seconds a line on `victory_gpu::memory` lists what of the PC
memory shared with the card (DXGI's non-local group) the layer holds, by kind
and by the source line that asked for it, largest first, then the sum, the
part of the group's use the sum does not cover (the driver's own, and places
not counted) and the group's use and budget (Anxwiety's census, pull request
36; `VICTORY_SHARED_CENSUS=0` turns it off; pieces cut from pool blocks are in
brackets and not summed, their blocks hold the memory). The hand-back's line
and the pressure line end with the process's private bytes and the shared
group's use. A PC of 16 GB runs out of that group's budget before it runs
out of anything else (issue 26), and this line is where it shows.

In a diagnostics build, `VICTORY_REGION_CENSUS=1` (off by default; not in
release builds; with it off nothing is kept and no clock is read) adds the
region census (`victory_gpu::region`): with the frame line, per frame and per
region of title memory (the descriptor heaps; the 32-bit reservation's lead,
write-combined and cached parts, and its five parts as the title asked for
them; the pool; the arena; other placeholders; other memory) the guard faults
and stores, blocks made read-only, kernel askings, refresh steps and bytes,
runs sent up to the card, the card's passes, and the submissions' copies and
fills, with their times. MB are 10^6 bytes, as in the frame line. A layout
line says where each region lies, whether the reservation's split was told by
the title or assumed, and what could not be kept for want of a slot ("not
kept: N heaps, N reservations, N placeholders, N parts"; `censum.py` marks
the gates when that is not 0).

In the game the title places a descriptor heap of 38 MiB at the
reservation's base, over all of its lead: the "heap" row is the lead (10 + 1
+ 27 MiB) and the "reservation lead" row is always 0. The parts line is the
one that separates the 10, 1 and 27 MiB parts; nearly all of the heap row's
work is in the 27 MiB part.

Standing at 1440 in the bench's window (2 December, build 688645ee; runs
c4_main and c4_main3; per frame, the mean of the two runs' medians):

| Region | Guard faults | Stores beside the guard | Blocks made read-only | Refresh steps | Known to copy nothing | Refreshed (MB) | Runs sent up | Sent up (MB) | Submitting thread (ms) | The same, refreshes by MB (ms) |
|---|---|---|---|---|---|---|---|---|---|---|
| Heap (the lead) | 112 | 259 | 112 | 40 | 13 | 16.09 | 128 | 12.49 | 2.75 | 2.84 |
| Reservation lead | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Reservation, write-combined 47 MiB | 6 | 2 | 6 | 7 | 3 | 0.62 | 147 | 0.52 | 0.22 | 0.12 |
| Reservation, cached 100 MiB | 68 | 80 | 68 | 1 | 0 | 6.55 | 18,083 | 6.65 | 1.36 | 1.38 |
| Pool (2,199 MiB) | 0 | 0 | 0 | 7,966 | 7,030 | 6.81 | 236 | 5.48 | 4.79 | |
| Arena (24 GiB) | 0 | 0 | 0 | 2,403 | 2,318 | 4.98 | 14 | 0.76 | 2.32 | |
| Other placeholders | 49 | 489 | 49 | 486 | 329 | 6.12 | 33 | 6.12 | 1.18 | |
| Other memory | 0 | 0 | 0 | 197 | 122 | 0.41 | 24 | 0.07 | 0.41 | |

"Submitting thread" is the submitting thread's time per region: its asking,
its refreshes' wall time, the time recording sends and passes, all shared
out (estimates; the counts and the MB are exact). The time of a step that
crosses an edge (the title's 174 MiB buffer begins in the heap's 27 MiB part
and runs to the reservation's end) is shared by the bytes it refreshed per
region. The last column pools the four reservation rows' refresh time and
shares it by MB refreshed instead (`censum.py`); the two readings agree
within 0.1 ms a row. A third run of the same build (fj20_on) gives the same
rows within 0.15 ms: heap 2.64, write-combined 0.22, cached 1.37, pool 4.91,
arena 2.31, other placeholders 1.19, other memory 0.39.

Against the log's own counts over the same spans: guard faults 240.16
against 240.15 and 234.26 against 234.29; blocks made read-only 241.13
against 241.15 and 235.80 against 235.76; kernel askings 218.95 against
218.99 and 223.11 against 223.10; MB refreshed 41.55 against 41.55 and 41.94
against 41.94. The shared times cover the frame line's refreshes (8.12 of
8.09 ms, 8.12 of 8.08), 2.40 of 2.79 and 2.31 of 2.69 ms of the submission's
asking, and 2.59 of 4.50 and 2.62 of 4.50 ms "for copies in the card's
memory": 1.9 ms a frame of that part is neither sends nor passes (gathering
what changed, the hashes' buffers, planning and closing the list) and is in
no region's row.

The census's own cost: the submitting thread's preparing is 25.5, 25.4 and
25.4 ms a frame with it on and 24.4, 24.7 and 24.9 ms with it off in the
same build (0.8 ms more), the world 35.4, 35.8 and 35.5 frames a second
against 36.3, 36.0 and 35.5. A release build has none of it: 36.8 and 36.5
frames a second against main's 35.6 and 36.4 in the same sittings, and the
text "region census" is not in its executable.

At 4K (one run, c4_4k) the write-combined part has 0.14 ms and 0.45 MB a
frame, the heap 1.07 ms, the cached part 0.67 ms, the pool 4.53 ms, the
arena 2.52 ms, other placeholders 0.48 ms (66 faults and 830 stores). On the
walk with camera turns (c4_walk) the heaviest frames over the turn steps
refresh, least / median / most: heap 9.7 / 22.1 / 28.8 MB, write-combined
0.00 / 0.79 / 2.03, cached 3.0 / 9.7 / 22.7, arena 3.4 / 6.9 / 106.1.

What the gates read (three standing runs at 1440, two with
`VICTORY_PORT_CONSTANTS=1`, the walk):
- G-d (the 47 MiB write-combined part): no. Its submitting-thread time is
  0.20, 0.24 and 0.22 ms (0.11, 0.12 and 0.12 ms by MB), against 3.0 ms; the
  heaviest turning frame refreshes 0.79 MB there (median), against 10 MB.
  About 1,720 of the submissions' copies and fills a frame lie in that part
  and are left to the card, with nothing refreshed for them.
  `VICTORY_PORT_CONSTANTS=1` takes 7.61 ms off the preparing against the
  census runs and 6.84 ms against the same build's flag-off runs (17.65 and
  18.00 ms with it), while the world falls to 23.6 and 23.3 frames a second
  (the submitting thread waits 10 to 11 ms a frame for the card); the share
  of that saving the 47 MiB part could give is 0.39 ms (0.21 ms by MB).
- G-c (guards outside the heap and the reservation): go, on faults and
  stores: 521 a frame, all in other placeholders (48 faults opened and 472
  stores beside the guard). Opened faults alone are under 100, and the
  guards' share of the refreshes there is 0.82 ms, under 1.0. The arena has
  no faults and no stores; its guard share is 0.81, 0.76 and 0.84 ms at 1440
  and 1.01 ms at 4K against 1.0 ms, so the arena's own level is not shown by
  these runs (the first round's build read 1.18, 0.92 and 0.84 ms).
- G-b (the pool): reopen. 4.86, 4.73 and 4.91 ms of the submitting thread a
  frame (4.53 at 4K), against 2.0 ms: about 200 kernel askings over 1.3 GB
  and about 7,970 refresh steps a frame, 7,030 of them known to copy nothing.

Known limits of these times (the counts and bytes do not depend on them):
- A thread that waits for a long copy's parts takes other work from the
  threads' shared queue, which can be the rest of the flush it is in. Refresh
  steps then run inside another step on one thread; the census keeps one
  step per thread, so the outer step loses the bytes and guard time it had
  noted and its time holds the inner steps' time too. How often this happens
  is not counted. It touches the rows with long copies (heap, cached,
  arena) and takes from the rows with short ones (pool); no gate above is
  near enough to its threshold to turn on it except the arena's own level.
- A window's first reading of the counters and the census's work in the
  submissions' copies and fills (about 10,000 a frame) lie inside the times
  the frame line reports; they are part of the 0.8 ms above.
- The census's tests need `--features diagnostics`.

The first round's build (aabdcaa5) booked a step's time at its first byte,
which left the write-combined and cached parts almost none of the refreshes'
time (0.06 and 2.04 ms; 0.12 and 2.71 by MB), and cost 2.45 ms of the
submitting thread a frame; its gates read the same three verdicts.

## The page file, and what happens when the game closes

Neo makes no page file and cannot remove one. `pagefile.sys` is Windows' own
file: its size is a Windows setting (System Properties, Advanced, Performance,
Virtual memory), it cannot be deleted while Windows runs, and a size Windows
grew it to stays until the next restart.

What Windows does by itself when the game closes was measured, 15 to 20
seconds after the window was gone:

| Run | Committed in all, before / while playing / after | Page file in use, before / while playing / after |
|---|---|---|
| Series S, 64 GB | 37.5 / 67.8 / 37.7 GB | 2,051 / 2,050 / 2,050 MB |
| Series X at 1440p, 64 GB | 38.1 / 83.9 / 37.9 GB | 2,038 / 2,038 / 2,034 MB |
| Series X at 1440p, 32 GB stand-in | 55.8 / 95.5 / 55.5 GB | 2,050 / 2,072 / 2,024 MB |
| Series S, 16 GB stand-in | 71.5 / not read / 71.6 GB | 2,024 / 4,172 / 4,182 MB |

So everything the game had committed is given back the moment it ends, and
with memory to spare nothing of it was ever written to the page file, hand-back
or not: Windows keeps the pages it was handed in memory until something else
wants the room. On the 16 GB stand-in 2.1 GB were written, and they stayed
after the game had closed: those are pages of the *other* programs on the PC,
which Windows moved out to make room and reads back when those programs touch
them again.

If the file itself is too large for your disk, that is the Windows setting
above. Do not make it small on a 16 GB PC (see "What a PC needs").

## A launch that stands still, and what it was

Some launches stood still about 100 seconds in, where the game's world begins,
and half a minute later the title ended itself: an access violation at
`+0x23cf683` (write 0x0), which is how the title leaves when a frame took too
long, and how most reports of "it crashed" end.

From 30 November `victory play` prints where every thread is when no frame
has begun for ten seconds (`VICTORY_STALL_STACKS=0`: not), so that such a log
says what stood still. The first one caught: a thread of Direct3D's inside
NVIDIA's `NvMemMapStoragex.dll`, the driver's store of compiled programs in
mapped files, holding the driver's lock; thirteen of the layer's pipeline
threads and one that translates a list waiting for it; the title's present
waiting for that list. It is the driver at its own cache while the world's
pipelines are first drawn.

It happened in 2 of some 340 runs before, and in 3 of some 35 runs in which the
process's memory, the driver's cache files with it, had been taken out of the
working set in the first minute and a half. Hence point 3 above.

**What the driver was doing (found 1 December).** When NVIDIA's store opens
one of its cache files it walks every record of it with a CRC32 check and
builds its index, all while it holds the driver's lock. Making the device
opens one file; the first task of the driver's background work opens the
other, and that task comes when the world's pipelines are first made. By
then the load has filled the memory and the file is no longer in Windows'
cache, so the check reads all of it (16 GB here) from the disk at about
0.45 GB a second, and the 16 GB it brings in run the PC short as well. The
background work is now off on NVIDIA cards and that file is never opened:
[docs/neo-changes.md](neo-changes.md), item 42. Windows takes that switch
only in developer mode; without it the work stays on and the log warns
(item 51).

Not done: keeping the title from ending itself after a long frame. It is the
title's own check, on its render thread after the present returns.

## Where the difference to Mandy is

Neo's peak working set was 10-11 GB above Mandy's in the bench (prison cell,
Series X, 1440, RTX 3090 Ti, 63 GB). Most of that is not memory the layer
commits: it is NVIDIA's shader cache file for the executable's name, mapped
into the process and read whole when the device is made. Figures from
earlier logs (runs named), not one controlled pair:

| Region | Neo main | Mandy | How measured |
|---|---|---|---|
| Peak working set (bench "peak MB") | 40.1-41.7 GB | 29.6-30.2 GB | bench-results.tsv |
| Working set at the menu, 12-45 s in | 18.1-20.9 GB | 6.0-6.5 GB | ds_neo98, bp_n4k, fj_m1440 (.mem) |
| Growth through the world's load | +20.5 to +23 GB | +23.1 to +23.6 GB | same files |
| Driver cache file in the working set | 14,094 of 16,384 MB from 13 s in | at most 512 MB | bg_b.watch; file sizes in DXCache |
| Peak working set without that file | about 26.8 GB | about 29 GB | bg_b.watch at the peak |
| PC memory shared with the card | 12.0-13.5 GB | 11.4 GB | each log's DXGI line |
| - windows of title memory | 8.3-8.9 GB (1,340-1,400 of 6 MiB) | 7.3 GB | shared census; Mandy's census |
| - texture staging blocks | 0.83-0.90 GB | 1.2 GB | same |
| - upload and scratch | 1.0 + 0.77 GB | 0.32 + 0.06 GB | same |
| Commit (private bytes) at the peak | 33.2-36.6 GB | not logged | not comparable yet |

The two files are `33cba9ddd953f4b6.nvph` (victory.exe, 16 GiB) and
`33cba9dd3cffeec2.nvph` (leonida.exe, 512 MiB). After the file's pages are
taken out they stay out: 0 MB in the three minutes of a walk (bg_b.watch).

`--set VICTORY_MEMORY_SAVER=1` (experimental, off; NVIDIA cards, since
2 December whether the driver's background shader work is off or not:
item 51) takes that file out of the process early ([docs/neo-changes.md](neo-changes.md), item
50). It has one part, `VICTORY_CACHE_FILES_EARLY=1`, which also works by
itself on any card: the pass over the driver's files comes 5 s after the
first sweep once no pipeline was made for 5 s (18 to 22 s after the start in
most runs, 49 and 57 s in two slow starts), not when the PC runs short at
the world's load.

Measured on 2 December beside main (c85b5fd2) with one instrument for both
(`loadwatch.py`: working set, private bytes and the file's pages each
second), stand1440 of the bench, build 3700d591:

| | Neo main | Neo with the switch | Mandy |
|---|---|---|---|
| Peak working set | 40.6-41.8 GB | 29.7-30.7 GB | 30.5 GB |
| The driver's file in it at that peak | 14,109 MB | 3 MB | 724 MB |
| The PC's lowest free memory | 3.3-4.1 GB | 14.1-14.6 GB | 17.9 GB |
| Peak commit (private bytes) | 37.1-38.1 GB | 39.4-39.9 GB | 34.2 GB |
| PC memory shared with the card, at most | 12.9-13.7 GB | 14.5-15.2 GB | not read |
| Frame rate in the bench's window | 36.3-36.7 | 35.2-35.8 | (docs/parity.md) |
| Frame rate from 3 minutes in the world on | 36.9, 36.9 | 36.9, 36.8 | |

(Main: five runs, lm_m1440a, lm_m1440c, j4_m1440, j5_m1440L, j5_m1440L2. The
switch: j4_on1440, j5_on1440L, j5_on1440L2 and the 150 s j5_faces_on. Mandy:
one run, lm_mandy. The last row is the two pairs of 480 s.)

- **What it gives**: 10.5 to 11 GB less in the process's working set at the
  peak, the same as Mandy's, and 10 GB more of the PC's memory free at its
  lowest. The pass takes 1.2 to 1.4 s on a thread of its own (2.0 s once;
  19,500 -> 5,500 MB) and the file's pages stay out (under 100 MB for the
  rest of every run). The hand-back for a PC that ran short (about 5 s of
  emptying where the world loads) does not come. They are pages of a file:
  Windows takes such pages by itself when memory runs out, so the gain is
  room for other programs and no emptying at the load, not a smaller game.
- **Commit is not lowered; on this PC it is 2 GB higher for the first six
  minutes.** With 12 GiB or more of the PC's memory free the layer keeps
  windows of title memory it no longer reads for five minutes, not 10 s
  (`ram_idle_ms`). Main is under that line while the world loads and the
  switch never is, so about 200 more windows of 6 MiB stay (1,540-1,625
  against 1,326-1,420). They go five minutes later: 480 s in, the windows
  were 1,157 and 1,176 against main's 1,178, commit 35.0 and 35.4 GB
  against 33.9, shared memory 10.2 and 10.6 GB against 10.1 (j5_m1440L2;
  the other long run of main reached the world 50 s late and ended before
  that). A PC of 32 GB or less does not keep them (`limited_host_ram`).
- **The first three minutes in the world are about 1 frame a second
  slower at 1440** (35.2 to 35.8 against 36.3 to 36.7 in the bench's
  window), and the same from then on. Two things, both from where this PC's
  free memory stands with the switch (14.1 to 14.6 GB). Under 16 GiB free
  the sweep of every second lets go of host textures whose title memory is
  unmapped (`host_texture_idle_ms`); it took about 10 ms on the submitting
  thread 5 to 8 times a run before the hand-back, never in a run of main,
  and never after it. And the hand-back for the process's size (over 20
  GB held, a quiet minute) comes about 135 s into the world, inside the
  window: 3.4 s on its own thread and some 20 s of frames 1.5 ms longer.
  Main has its hand-back at the load. One run with
  `VICTORY_HOST_TEXTURE_SWEEP=0` and no hand-back in its window had main's
  frame rate (36.5, j5_on_ns): one run, so the split between the two is
  not settled.
- **4K**: 30.4 and 30.5 against 30.4 and 30.5; 125 and 126 frames over 50
  ms in the window against 101 and 116 on main and 116 with the switch off
  (the hand-back's seconds).
- **With `VICTORY_TEXTURE_POOL=0` and `VICTORY_TEXTURE_MAX=1024`** (two
  pairs): 36.0 and 36.7 against 37.2 and 36.7; 7 and 10 frames over 50 ms
  in the window against 2 and 1, single frames of 55 to 118 ms about every
  15 s between the cutscene's end and the hand-back (the one looked at
  came 0.3 s after such a sweep, 61 ms of it waiting for the card), and
  one of 51 ms after it. Peak working set 29.9-30.2 GB against 40.5-40.6.
- **The picture** is within main's own run-to-run difference (the last four
  screenshots: 1.7 to 2.3 against main, main against main 1.8 to 2.7), and
  the faces of the cutscene change from one screenshot to the next 4 s
  later. No crash, stall print or device lost in the 10 runs of this build
  with the switch (nor in 9 of the build before it).
- **Not measured**: a real PC of 16 or 32 GB, AMD and Intel cards, another
  PC's driver file (this one is 16 GiB; the gain is as large as the file),
  sessions over 8 minutes.

The stream bound after SandBar-developer/VIctory-SandBar e4142045
(`VICTORY_STREAM_BOUND=1` with `VICTORY_WINDOW_KB=256` and
`VICTORY_WINDOW_TAILS=1`) was built with it (8aadcd2e) and taken out again
(3700d591): in its one run beside main it committed 39.8 GB against 37.7
and held 14.2 GB of shared memory against 13.4, in 17,004 pieces of 256 KiB
against 1,600 windows, because each stream address named a window of its
own.

## What is not done

- **Commit is not lowered.** The hand-back frees memory, not commit: a PC
  whose RAM and page file together are too small still runs out (issue 26).
  The layer's rule for low commit holds textures back; it does not give
  commit back yet.
- **Windows of title memory hold 2.5 times what is read in them.** A finer
  grid was measured and made it worse (40 to 42 GB committed against 33).
- **The driver's cache is 41 GB on disk** for this title, because the
  translated programs are large.
