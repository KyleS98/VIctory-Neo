# What was tried for speed, method by method (28 November 2026)

One PC: Ryzen 9 9950X3D (16 cores in two dies; the die with the large cache is processors 0 to 15), GeForce RTX 3090 Ti
24 GB (driver 616.92), 64 GB RAM, Windows 11, power plan Ultimate Performance. One scene: the prologue's cell, about
4,450 draws a frame, Series S profile at 1920x1080, DLSS off, hands off. A run is 4.5 to 5 minutes; its first half
minute in the cell is left out. Frame rates are medians of the 5-second readings; frame times (median, 95th and 99th
percentile, in ms) are of the builds that log them. Two runs of one build differ by up to 0.4 frames a second
(39.5 and 39.3; 39.1, 38.7 and 39.0), so **anything under 0.5 is nothing**.

Where the day began: 30.7 frames a second. Where it ended: 39.0 to 39.5 by run as shipped (frame 24.7 to 25.1 ms at the
median, 31 to 32 at the 95th percentile, 35 to 36 at the 99th), and 40 with the one opt-in switch that gained.

## What moved the frame

| Method | Where it comes from | Measured | In Neo |
|---|---|---|---|
| The title's threads on the large-cache die (its own choice of processors), the layer's on the other, four threads translating lists | what Process Lasso users do by hand; games with their own affinity masks | nothing pinned: 34.8 (frame 28.1 / 33.2 / 34.8); the layer roaming: 35.2; a core to each of the title's processors, the layer roaming: 35.1; all on the large-cache die: 38.2; the two dies swapped: 37.4; **as shipped: 39.4** (24.9 / 30.7 / 35.1) | on |
| The loop that kept the card's clocks up, off | (the layer's own) | with the loop: 34.5 and a 95th percentile of 44 ms; **without: 39.4 and 31 ms**. The card is in its highest power state either way | off |
| Translated shaders that wait less (per-lane loops proven once: the "waterfall shape") | shader recompilers of emulators | the card's time by command 27.6 to 24.4 ms a frame; 35.8 to 36.9 | on |
| Write tracking without its one lock in the way (faults open their block unlocked, a faulting store done beside the guard, one page asked about, a queue of let-go objects to each thread) | dirty-page tracking of emulators and of virtual machines | 32.6 to 30.1 ms a frame together, by turns in one run | on |
| Frames shown as soon as presented (a tearing swap chain; upstream's) | "VSync off" of every game | 38.5 against 37.7 | on |
| Big card copies compared only where written lately (upstream pull request 501, ballsimulation) | (the layer's own) | 40.1 and 40.0 against 39.4 and 39.0 (two builds, a run each); the picture the same cell by cell | in the tree, off unless asked for (`VICTORY_LAZY_COMPARE_MB=64`, `VICTORY_LAZY_NARROW=1`). Not together with `VICTORY_WC_BAR=1`: on an i5-13600KF with an RTX 3080 Ti the street lights went out, the cars' colours changed and the screen went black within about two minutes (issue 33) |
| Compiler settings (thin link-time optimisation, one codegen unit, AVX2) and another allocator (mimalloc) | every shipped game | 31.7 to 31.9; the preparing thread 29.3 to 28.7 ms a frame | on |

## What did nothing, or harm

| Method | Where it comes from | Measured |
|---|---|---|
| Profile-guided optimisation of the layer (counts taken in this scene; sixteen codegen units, since with one the optimiser ran over twenty minutes on the last crate and was stopped) | browsers, game engines, compilers themselves | 38.5 and 38.8 against 39.3, 39.0 and 38.8 in turn: nothing. (The build that takes the counts runs the scene at 29.4.) |
| Another linker (the toolchain's `rust-lld`) | build systems of large games | a build's matter only: the last crate again in 42 s against 44 s with the default linker, nearly all of it the compiler's own whole-program step. Not run in the game |
| Half the pixels to draw (DLSS Performance, the scene at 960x540) | every modern game; dynamic resolution | 39.7 against 39.4 (Quality: 39.5). **The frame is not the card's** |
| The NVIDIA driver's "prefer maximum performance" for the program, in place of the keep-awake loop | driver tweak guides | 38.2 against 39.4: the card was in its highest state before (P0 in 66 of 71 two-second samples, in 82 of 85 with the setting) |
| That driver setting and the loop together | | 34.2, as the loop alone |
| The title's own 40-frames mode | the console's performance modes | 38.0 against 39.4 (frame 25.9 / 31.4 / 34.2 against 24.9 / 30.7 / 35.1): a little slower and no evener |
| The process at High priority | Process Lasso, task manager | 39.2 against 39.4: nothing |
| The title's stores that change nothing, patched to look first (the tree's `VICTORY_WRITE_SITES`) | game patches, code hooks | 27 such stores found in a run and patched in the next: 39.3 against 39.4; the preparing thread 17.9 ms a frame against 18.5 |
| Upstream's memory stack (texture slots given back, allocators trimmed, small buffers packed) | texture streaming budgets | 38.5 against 39.4; the process held as much memory (36 to 41 GB by run) |
| A submission's askings holding only their own pages (upstream pull request 697) | lock splitting | 39.4 against 39.7 without |
| Write-combined buffers with one copy on the card (upstream 481, `VICTORY_WC_BAR=1`) | | 39.4; the preparing thread 0.6 ms less |
| FSR 3 frame generation in its asynchronous mode (the in-between frame made on FidelityFX's own queue and thread) | the library's own option | lost the card at the first frame of the scene, in two runs of two (Series X, 2560x1440, DLSS Performance); the two plain runs between them ran 32.9 and 33.0. The switch for it is out of the tree again |
| Two frames in the line (`VICTORY_SUBMIT_FRAMES=2`) | render-ahead queues | +0.4 once, nothing at the shipped settings; one more frame of delay |
| More submissions joined into one | draw-call batching | nothing, and the dark patch on the cell's wall in 3 runs of 5 |
| Asking the write tracker ahead, or on a helper thread; lock-free last-write stamps; barrier waits left out; the preparing thread on a core of its own; a shorter wait on the tracker's lock | | -1.2 to +0.5, none kept |
| 41 more programs of the ray-tracing structures' inputs left out | "effects off" patches | +0.3 |

## What was not built, and what it could bring

- **The game telling the layer what it wrote** (hooks on its descriptor writes, buffer writes and small copies). The tree
  has one such patcher already, for stores that change nothing (above). The rest would save part of the preparing
  thread's refreshes (6 to 9 of its 19 ms a frame). That thread is one of two things the frame waits for, so the gain
  is bounded by the other: the title's own main thread.
- **The preparing thread in two stages.** The same bound.
- **The title's own ray tracing** (`VICTORY_BVH_BUILDER=1`). Not a speed method: it is what would make the light right.
  Upstream measured 35 to 23.5 frames a second with it on an RTX 5080 and a picture more broken than without.
- Not tested, each needs something this session could not do: hardware-accelerated GPU scheduling (a restart),
  large pages (a policy change and a new sign-in), overclocking.

## What the frame waits for now

- Not the card: half the pixels changes nothing, and it sits in its highest power state at 83 to 87 % busy.
- The title's own main thread and its render thread: in a timeline of the frame they are the longest chain in four
  frames of five, about 22 ms of the title's own code.
- The layer's thread that prepares the card's work: 18 to 19 ms a frame. Slowing the layer's code shows how close
  behind it is: the build that counts for the profile runs the same scene at 29.4.

Frame generation is not in this table: it shows more frames (73 with FSR 3 at 2x here) and renders no more.
