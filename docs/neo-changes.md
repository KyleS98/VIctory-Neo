# What Neo adds, change by change

The full list behind the summary in the [README](../README.md#what-neo-adds): every change Neo makes on top of
the tree it is built on, in the order it was made, with what was measured for it. Measured on one PC unless
said otherwise: GeForce RTX 3090 Ti 24 GB (driver 616.92), Ryzen 9 9950X3D, 64 GB RAM, Windows 11.

Changes on top of the tree it is built on, each measured in the game on the
PC above. The first three were sent to that project as pull requests; the
others have not been sent yet:

1. **The Series S profile keeps the title's own upscaler** where no DLSS is
   set up. The title picks FSR 4 on a Series S; translated, that is the
   dearer of the two. 28.5 to 30.9 frames a second in the cell, 88 to 38 MB
   of title memory copied a frame. (With DLSS or frame generation set up the
   title's FidelityFX path is left as it is: they need it.)
2. **A pipeline cache left by other launches is dropped once.** Here a cache
   filled by launches of other configurations drew a shirt without its
   print, and a fresh one drew it right. Neo drops a cache it has not
   written its list of static samplers beside, once; every launch then
   makes those samplers in the same order. That order is what goes wrong
   on fxceless's tree ([measured](https://github.com/fxceless/victory-fork/issues/1459)),
   but on this tree pipelines with static samplers never come from the
   cache, so **the cause of the missing print here is not known yet**: the
   fresh cache is what fixed it, not the order. (Pull request in draft
   until that is tested.)
3. **The console's per-lane descriptor loops run once instead of once per
   distinct value** (a [pull request](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/458),
   in draft). The translator proves only some of these loops and runs the
   rest as loops that cost four group barriers a pass on a card whose waves
   are half as wide as the console's. A check of the loop's shape proves
   32,106 more of them: the title's commands take the card 24.4 ms a frame
   in the cell where they took 27.6 (each command timed on its own), one
   program alone 3.5 ms less. It was out of the build for a day because a
   wall in the cell showed a dark patch in 3 runs of 5 with it; the patch
   turns up as often without it (see above), so it is back in.
4. **The layer's threads stopped standing in each other's way** (28
   November). A timeline of the frame showed where they did:
   - The eight threads that record the title's lists each lost 3.3 of the
     22 ms a frame they work waiting for one lock, to hand back objects the
     title had let go of. Each now has a queue of its own.
   - On a processor of two dies the title keeps its threads on one die
     (its own choice of sixteen processors) and the layer's ran on both,
     half the time beside the title's, whose main thread's own work is the
     longest part of a frame. They now keep to the other die
     (`VICTORY_OWN_CPUS=auto`), and the lists are translated by four
     threads there where eight ran everywhere.
   - Five to eight of the title's threads at a time stood 2 ms and more in
     their write faults behind the write tracker's lock
     (`VICTORY_FAULT_UNLOCKED=1`, a switch of the tree's, now on), a store
     that faults is done beside the guard (`VICTORY_STORE_BESIDE=1`, the
     same), and a fault asks about its one page where it asked about a
     region of hundreds of megabytes (17 to 3 ms a frame of the title's
     threads' time).
   - The loop that kept the card's clocks up took a tenth of the card here
     (`VICTORY_CARD_AWAKE=0`).
   Together with the loops above: 30.7 to 38.9 frames a second in the cell,
   the same draws, the picture the same within what two runs differ by.
   What limits it now, each at about 25 ms a frame: the title's own main
   thread (22 ms of its own work), the layer's thread that prepares the
   card's work (23 ms), and the card (23 ms). (A later test took the card
   off that list: with half the pixels to draw the frame rate is the same.)
5. **The game keeps its speed above 30 frames a second**, and **keyboard and
   mouse** (both above).
6. **Rooms without the white glow** (28 November). In the first house of the
   story a terrarium's glass was a white box, a table top, a patch of floor,
   a microwave's door and a wall clock were white, and white specks stood in
   the air. Two things, both the sky's light getting into a room because the
   title's rays, which would find the walls, do not run:
   - The reflections the title resolves after tracing hold the sky's light.
     [Ahyildiz's change](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/818)
     (from TaynanGT/Vice-Tay and Serph91P's work on avatarmanz's tree, an
     idea of beloooo's) holds them to the light around; Neo has it on. With
     it the glass is clear, the snake behind it is seen, and table, floor,
     door and clock are as they should be.
   - The dust in the air takes its light from a volume the title's rays
     fill, which held the sky's light too. `VICTORY_AMBIENT_ALPHA` (new in
     Neo) bounds it as the tree bounds the air's light: in a dark part of the
     picture 20 specks without it, 3 with it.
   Each was flipped on and off inside one run, in one view, because that
   save starts in a room of its own choosing every time; on the deck outside
   the picture is the same with and without, but for a glass door that is
   darker. Neither costs frame rate that can be measured (39.3 against 39.4
   in the cell).
7. **The tree it is built on, as of 28 November** (its `main` at `63b902f`):
   frames are shown as soon as they are presented (38.5 against 37.7 here),
   the keyboard's stand-in pad reads its letter keys by their place, not
   by their letter, and there are fixes to shaders and to the loader. One of its new defaults is left off: the memory stack
   (`VICTORY_SLOT_EVICT`, `VICTORY_ALLOCATOR_TRIM`, `VICTORY_BUDGET_PACK`)
   ran 38.5 frames a second here where 39.4 ran without, and the process
   held as much memory either way.

8. **Mirrors reflect** (28 November, evening). The bathroom mirror of the
   first house showed the sky. The title draws what a mirror shows as a
   second view of its own, and two things kept that view empty and then
   black:
   - The title marks the mirror's pixels by writing the view's depth image
     from a pixel program, in the same list of commands that then draws the
     view against it. The layer keeps such writes beside the depth image and
     brought them over only when the list closed, so every draw of the view
     was tested against the image as it had been and drew nothing. They are
     now brought over before the next draw that tests against the image.
     (invismann's
     [pull request 1541](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1541)
     to the tree this is built on does the same thing more generally, found
     independently; it had not been tied to mirrors.)
   - The title lights the view from the probes its rays fill, so without
     the rays the view had the sun's direct light alone: a black room.
     Right before the title draws the sky into the view, Neo adds the light
     around (what the estimate gives the room itself) times each surface's
     own colour. `VICTORY_MIRROR_AMBIENT=<multiple>` scales it, `0` turns it
     off.
   The mirror now shows the character and the room behind him, about as
   bright as the room beside it; its light has no direction, so faces in it
   are flatter than on the console. Checked in that bathroom at 1920x1080 and
   at 2560x1440. The cell ran 38.8 frames a second in one run where the
   builds before ran 39.0 to 39.5, and 32.9 against 32.3 to 32.5 at
   2560x1440 with frame generation: no cost that stands out of the runs'
   own spread.
9. **2560x1440.** The interface is the right size there (menus and HUD were
   1.5 times too large): Remorc-e's
   [pull request 541](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/541)
   is carried. New in Neo, and experimental: the Series S profile with a
   2560x1440 picture (`--series-s --s-1440`), which is that console's
   lighter scene shown at the larger size.
10. **For the title's own rays** (`VICTORY_BVH_BUILDER=1`, still off):
    gtport646 found ([issue 3](https://github.com/VIctory-Neo/VIctory-Neo/issues/3))
    that one program of 64-lane waves, which sums the shader bins' offsets,
    was run as two halves each summing alone; it now takes the exact form.
    CowboyBingus's
    [pull request 1161](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1161)
    (`VICTORY_BVH_SIZE_COPY=1`) is carried. With both, the first house is no
    longer grey and blotchy with the rays on. And
    `VICTORY_BVH_WATCH=1` counts what the title asks its builder for (it
    asks in Direct3D 12's own structures: in the cell, per frame, about 50
    bottom-level structures, refits where read, and one top-level build of
    1,800 instances).
11. **Carried from open pull requests to that tree and measured here, with no
    gain on this PC** (39.5 against 39.4 in the cell; 32.3 against 32.5 at
    2560x1440): 1014 (Mikael Järvinen), 1038 (shreezzz), 394
    (BlackBookOfficial), 1094 (Ethan Anderson). Their authors measured gains
    on other cards and with less memory. 1093, by the same author as 1094,
    is not carried: together with Neo's own placement of threads it stalled
    the game here (28.6 frames a second with frames of seconds).

12. **A full card frees textures again while the PC is short of memory**
    (28 November, late;
    [issue 7](https://github.com/VIctory-Neo/VIctory-Neo/issues/7), reported on
    an RX 6900 XT with 16 GB beside 32 GB of RAM). Idle textures leave the
    card by two rules: the card's own, as it nears its limit, and one for
    the PC's memory, which takes only textures whose title memory is no
    longer mapped. Since pull request 394 was carried, the PC's rule was the
    only one asked while the PC's memory was tight (under 8 GB of commit
    left, or under a quarter of RAM): a card at its limit let nothing else
    go, new textures waited ("no room, new textures wait" for 12 of that
    session's 21 minutes), and walls stayed black. Both rules are asked now
    (`VICTORY_SWEEP_BOTH=0`: as it was). Imitated here with the card's
    budget held to 11 GB (`VICTORY_VRAM_BUDGET_MB`) and the PC's room to
    3.7 GB (`VICTORY_HOST_ROOM_MB`, new, a test): no room in 22 of 53
    samples and 9,500 textures waiting before; room in all 53 and 700
    waiting after, with the cell's wall textures back.

13. **Upstream's main of 29 November is in** (`f9dfb76f`, 388 commits past
    the base before: faces that showed only eyes and teeth, the trees' culling
    on NVIDIA cards, the title's own temporal pass as an option, a
    mouse-and-keyboard bindings file, and much more; that tree's README has
    them). Where Neo goes another way than that tree:
    - **No compute program of the title is refused on an NVIDIA card.**
      Upstream's main refuses 38 of them there since two stricter rules in
      its translator (its pull request 43, a proof for writes to a wave's
      shared memory, and a rule that keeps a skip around any loop): the
      reflections' ray prepass, the temporal resolves, the particles'
      updates, the shadows' classification. Merged as it was, rooms and
      title cards came out white here, and with the worst of it mended the
      sun still did not reach characters (the cell's window: no light on
      the hair and the shoulder). Neo takes both rules back out and carries
      aventureroestelar-source's open
      [pull request 1504](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1504)
      (the shader part: wave64 programs folded exactly onto 32-lane cards),
      with which 17 of those programs have an exact form where they had an
      approximate one. A full preload leaves no shader untranslated (6
      before the merge).
    - **Neo's own placement of threads stays, upstream's is off**
      (`VICTORY_CACHE_CORES=0`, `VICTORY_SUBMIT_CORE=0`). Together they
      stalled on a Ryzen 9 9950X3D: 31.9 frames a second with frames of up
      to 2.2 s, and upstream's alone 8.1, where Neo's alone ran 34.9.
    - The fix of item 12 is in this tree's shape (its sweep also has a
      flush on F7 and F8).
    - Of the pull requests of items 10 and 11, 394 and 1161 are upstream's
      own now, and 1094, closed there, is no longer carried; 1014 and 1038
      still are.
    - Upstream leaves the reflections' miss program out for opaque and
      transparent surfaces; that is kept here (`VICTORY_RAYMISS_KEEP=1` runs
      it, and Neo's stand-in after it, as before the merge: 32.2 and 33.1
      frames a second in the cell where it runs 33.5 without).
    The prologue's cell at 2560x1440 with frame generation: 33.5 frames a
    second in two runs (33.0 and 33.1 before), frames of 29.4 ms at the
    median and 41.5 at the 99th percentile (30.0 and 44 to 45). Over the
    opening and the cell its frames match the build before's as closely as
    two runs of that build match each other.

14. **For cards of 8 GB: carried, and what was measured** (29 November).
    RomanFama592's open
    [pull request 1944](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1944)
    to that tree is in: past its budget the card takes no first upload of a
    texture whose size is not known (each was weighed as one byte and always
    fitted) nor one that only fills again what eviction just freed, and
    render targets, depth and what shaders write are given a high residency
    priority, so that Windows pages textures before them. Its author
    measured 3 to 5 frames a second before and 14.9 after on an RTX 4060 Ti
    8 GB. Here, on a 24 GB card held to a 7,062 MB budget
    (`VICTORY_VRAM_BUDGET_MB`; nothing is paged, so only what the layer
    puts on the card shows), it refused 9,045 such uploads in four minutes
    where none had been, and changed no frame rate at the play settings
    (33.1 against 33.2). It does not bring the card under that budget by
    itself: 7,192 MB in use, 1,589 MB of it free inside texture blocks.
    `VICTORY_TEXTURE_POOL=0` does (5,578 MB; 38.4 frames a second against
    37.8 with the blocks, on the Series S profile at 1280x720). That switch
    is not a default yet: it waits for a report from a card of 8 GB
    ([issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10)).

15. **Keyboard and mouse for real** (29 November). The mouse aims the
    camera directly (`VICTORY_NATIVE_MOUSE=1`: MaroonCoffee's native aiming,
    after lyufeng000, taken from that tree and made opt-in here, with Neo's
    key layout kept and its keys moved off Neo's own), and the game's
    prompts show the keys that layout really uses (MMaddoux's key prompts
    and Xiaobonor's choice of prompt art, adapted to `VICTORY_PAD_KEYS`, the
    native mouse and the driver's seat). Played by hand; the README's
    keyboard and mouse section has the switches.
16. **Indirect light at its full strength, and three pull requests of
    Melow-code's** (29 November).
    - The title fills its environment BRDF table once, with three loops of
      1,024 samples a pixel; a pixel program's loops are cut at 128
      iterations here (larger caps once lost the card), so the table was
      never written and everything lit indirectly came out at half to two
      thirds. For those three programs the cap is 4,096
      (`VICTORY_LONG_LOOPS`). Found and measured by gtport646
      ([issue 3](https://github.com/VIctory-Neo/VIctory-Neo/issues/3)). Here:
      the cell's right wall 25.5 to 35.4 of 255 and its sheets of paper
      26.0 to 37.0 (two runs each way, agreeing within 0.5), the bathroom
      of the first house from 79 to 97 over the picture; no frame rate
      changed (36.0 and 35.4 against 35.8 and 36.2 without frame
      generation; Series S 38.5 against 38.9).
    - [12](https://github.com/VIctory-Neo/VIctory-Neo/pull/12): the carry of
      `s_lshl<n>_add_u32`. [13](https://github.com/VIctory-Neo/VIctory-Neo/pull/13):
      BC7 dictionary indices in BCPack, as upstream has them.
      [14](https://github.com/VIctory-Neo/VIctory-Neo/pull/14): the wave64 fold
      takes its branches by the wave, with nine smaller faults mended: 223
      of the title's wave64 programs now fold exactly on a 32-lane card
      where 213 did, none is newly refused (2,677 of 2,682 compute programs
      translate, as before), and every one passes the DXIL validator.
    - Tested together under one preload: the cell twice, the Series S
      profile, the first house with its mirror, the deck. No error, nothing
      untranslated, no green, the wall's photo in every grab.

17. **Two more pull requests, and options for launchers** (29 November).
    - [19](https://github.com/VIctory-Neo/VIctory-Neo/pull/19) (rgroenewoudt): a
      buffer's size is asked through a heap handle of its own, so that AMD's
      shader compiler no longer crashes building a pipeline on an RX 9070
      (the game stopped two seconds after its start there). Checked here on
      an RTX 3090 Ti for what it costs the other cards: every program of the
      title translates and validates as before, the shader tests pass, and
      after a full preload the cell (35.6 and 36.1 frames a second against
      36.0 and 35.4), the first house and the deck are unchanged. The fix
      itself is its author's to confirm: no Radeon here.
    - [18](https://github.com/VIctory-Neo/VIctory-Neo/pull/18) (zevorn): the
      ambient probe gather runs in groups of 64 threads. Its author measured
      0.55 to 0.29 ms for the pass on an RTX 3060 Ti with bit-identical
      output; here the frame rate and the picture are the same within what
      two runs differ by.
    - `victory play --native-mouse --keys pc`: the two keyboard and mouse
      switches as options of their own. Launchers that work across forks
      read `play --help` to know what a build takes
      ([DismalWraps/VIctory-Launcher](https://github.com/DismalWraps/VIctory-Launcher)
      does), so they can now offer both.
    - Not merged: [16](https://github.com/VIctory-Neo/VIctory-Neo/pull/16), a cap
      on empty texture blocks under budget pressure. Held to a 7,062 MB
      budget the card ends at 7,264 MB with it and 7,268 without: the
      memory there is in blocks that are partly used, not in empty ones.

18. **Why it stutters, measured** (29 November). Not a fix yet: what it is, the tools that
    show it, and what helps today.
    - Two lines in the log: `victory_gpu::long_frame` says, for every frame that took 1.6 times
      the usual and 45 ms or more, what that one frame spent (copies of title memory, textures,
      waiting for the card, copying back, the rest) with the frames before and after it; the
      frame-times line now ends with how much one frame differs from the next on average.
    - What they show, in the prologue's cell at 2560x1440 with DLSS Performance and FSR 3 frame
      generation: frames are delivered unevenly. Standing still at the window one frame
      differs from the next by 6.5 to 8.1 ms on average (median 30 to 33 ms, 99th percentile
      52 to 67). Walking into the room and looking around, about 30 to 55 frames a minute take
      over 50 ms, and a long frame is nearly two frames in one: about 10,400 draws where 5,000
      to 6,200 is usual and 93 MB of title memory copied where 45 is, with a short frame (14 to
      22 ms, few draws) often right behind it: 52, 18, 65, 18 ms. The mean rate holds at 31.
    - What did not help (two runs each, same counts within their spread): the texture bytes
      sent to the card held to 32 MB a frame, 14 threads for the copies in place of 8, two
      frames in the line, a cap of 30 where the scene sustains 31, and two pacers of my own that
      held the title's wait before each present to an even interval (not in the tree).
    - **What helps: a cap the game can hold.** `--fps 30` at the window (it sustains 33
      there): 1.5 ms from frame to frame, 95th percentile 35.9 ms, 99th 39.7. `--fps 28`: 1.1
      ms there, and 3.0 to 4.1 ms looking around the room where uncapped it is 6.2 to 7.1, with
      25 to 35 frames over 50 ms in place of 33 to 54. The cost is the rate: 28 rendered and 56
      shown where uncapped runs 31 to 33 and 63 to 66. Uncapped the title is told to run at 60,
      which it cannot; with a cap it is told the cap. A cap that follows what the scene holds
      is the next step; the lumps themselves (the doubled draws and copies on a camera swing,
      card waits of 25 to 29 ms in some frames, frames of 120 ms and more as a scene comes in)
      are still there.

19. **Memory the game does not touch goes back to Windows when the PC runs
    short** (29 November). On the test PC the game process holds 40 GB in
    memory at 2560x1440 with frame generation, and a play session with more
    held by other programs ran down to 2.6 GB free and stood still for
    16.8 s. Where the 40 GB are, read from outside the process
    (`VirtualQueryEx`, `QueryWorkingSetEx`) and from the diagnostics build's
    memory lines:

    | What | In memory |
    |---|---|
    | The display driver's own shader cache files, mapped by it (`*.nvph`: one of 16 GB, one of 4 GB) | 13.1 GB |
    | The PC's memory shared with the card (as DXGI counts it): copies of windows of title memory 5.4 GB (889 of 6 MB, of which 2.1 GB was ever asked for), the lists' scratch memory 1.0 GB, upload blocks, staging | 9.9 GB |
    | The process heap (the title's threads and the drivers) | 3.2 GB |
    | The layer's own allocations (1.35 GB alive in 3.0 GB committed) | 3.0 GB |
    | The title's heaps, and its pages | 2.3 GB + 2.3 GB |

    (The 168 write-combined allocations of 64 MB that the address space
    also shows are the texture blocks: the card's memory, not the PC's.)

    Most of it is not touched again. The working set emptied once from
    outside: 40.0 GB to 2.3 GB, 3.8 GB half a minute later with the game
    running on, the PC's available memory from 5.0 to 24.5 GB, and no frame
    of the seconds after over 62 ms. So the layer now does that for its own
    process when the PC has less than a tenth of its memory free (3 GB at
    least, 8 GB at most; `VICTORY_TRIM_MB=<n>` names the line,
    `VICTORY_TRIM=0` turns it off), on a thread of its own, no sooner than
    half a minute after the last time. In a run it came at 6,233 MB free
    during the opening's load: 39,740 to 5,414 MB in the working set in
    4.9 s, 22,246 MB free after it, the process at 15.7 GB a minute later;
    that minute had 33 frames over 50 ms and 9 over 100 ms, where three runs
    without it had 34 to 69 and 7 to 8. What is taken stays valid: a page
    touched again comes back, without the disk while Windows still has it.
    The older rule (under 3 GB free: fewer textures made ahead, spare upload
    memory let go) is still there behind it; alone it came too late.

    Not done: the windows of title memory hold 2.5 times what was asked for
    in them, and the driver's shader cache is mapped whole. Both are memory
    the trim hands back, not memory that is no longer taken.

20. **A frame rate that follows what the scene holds: `play --smooth`**
    (29 November; `VICTORY_PACE=1`, off unless asked for). Item 18 found
    that frames come unevenly without a cap and evenly at a fixed rate the
    scene can hold, and that the right rate is another in every scene. With
    `--smooth` a whole rate is held and stepped by how the frames keep it.
    A frame is late when it took 6 % longer than the interval held; every
    sixty frames: six in ten late at the clock's own rate, the highest whole
    rate that leaves a tenth of room over what they took; three in ten late
    for a rate held, one rate down (six in ten, two, or to what they took);
    fewer than one in twelve late twice in a row, one rate up, then two,
    then four at a time while the frames go on keeping them. A rate that
    was late at once is not tried again for half a minute, twice as long
    each time it fails. The title is told each rate as `--fps` tells it, by
    its frame time in its own data (title build 1.0.2.1 only): its limiter
    then paces the frames where they begin, which is what makes lateness
    say something. It never goes over the rate asked for, so `--fps` still
    caps it and a light scene runs at 60.

    Measured in the prologue's cell (2560x1440, DLSS Performance, FSR 3
    frame generation; the scripted walk back from the window with four
    swings of the camera; builds of one evening, runs of four and a half
    minutes):

    | | Frames a second | One frame to the next | Frames over 50 ms | Long frames (1.6 times the usual) |
    |---|---|---|---|---|
    | Uncapped | 30.7 | 7.3 ms | 48 | 39 |
    | `--fps 28` | 27.6 | 3.9 ms | 30 | 16 |
    | `--smooth`, two runs | 27.4 and 29.0 | 3.4 and 4.8 ms | 25 and 46 | 14 and 34 |

    About half the unevenness for 2 to 3 frames a second: what a fixed cap
    gives where its number fits, without the number. It still hunts: 28 and
    36 changes of rate in those two runs, between 27 and 34 a second, as
    the camera went between the window (the scene holds 33 there) and the
    room (31), and the second run's weaker numbers are that. To do: steadier
    near the rate a scene holds, and rates for a 120 Hz display.

    Three earlier forms did not hold, and are in the code's comment
    (`frame.rs`, `mod follow`) with their numbers: the interval changed
    every twelve frames by lateness and time waited, the title left at 60
    (it swung between 16.7 and 37 ms); the scene measured for sixteen frames
    twice a minute (the title is slow to speed up again: the cell ran at 19
    to 26 where it holds 31); the rate made of the time the layer's side
    works on a frame (a fifth less than the frame needs once it is held: 67
    changes of rate in four minutes).

21. **Cards of 8 GB start with settings of their own** (29 November). With
    the defaults such a card went over its budget at the first scene change
    and stayed there at 2 to 3 frames a second, with textures waiting as
    blurred or black squares
    ([issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10), an RX
    6600; [issue 23](https://github.com/VIctory-Neo/VIctory-Neo/issues/23), an
    RTX 5060). ItzAdoman found on the RX 6600 what changes that, and
    measured it: 16 to 18 frames a second in chapter 1 with textures
    loading. `victory play` now asks the card for its memory and, under
    9,000 MB, starts with that set: `VICTORY_TEXTURE_POOL=0` (textures as
    allocations of their own: the blocks of 64 MiB kept 1.4 to 1.7 GB free
    inside them), `VICTORY_SLOT_EVICT=1`, `VICTORY_ALLOCATOR_TRIM=1`,
    `VICTORY_CARD_ROOM_FOR_TARGETS_MB=256` on the Series S profile and 768
    on Series X (it was 3,072, sized for a 1440p picture), and
    `VICTORY_TEXTURE_ROOM_PERCENT=94` where frame generation is off.
    `--card-mb <MB>` gives the card's memory in place of what is found (0:
    not looked for); a saved F1 choice and `--set` still win. On the test
    card held to a budget of 7,062 MB (Series S, DLSS off, the prologue's
    cell):

    | | Defaults before | The small card's settings |
    |---|---|---|
    | The card at the end | 7,420 MB (358 over) | 6,304 MB (758 under) |
    | Free inside texture blocks | 1,375 MB | 0 |
    | Texture copies alive | 2,794 MB | 3,313 MB |
    | Textures waiting | 5,949 | 4,353 |

    Not confirmed by me on a card of 8 GB (there is none here); cards of
    10 GB are not included, for want of a measurement.

22. **Smaller things of 29 November.**
    - **A lock let go where the base plane is presented alone**
      ([pull request 24](https://github.com/VIctory-Neo/VIctory-Neo/pull/24),
      Melow-code): where the two-plane composer could not be made, the
      present called itself with its own lock still held and waited for
      good; `drop` of a reference is an error in that crate from now on.
    - **The fold's late mask joins have their values**
      ([pull request 22](https://github.com/VIctory-Neo/VIctory-Neo/pull/22),
      Melow-code, a follow-up to 14): a join of numbers that only a later
      join of lane masks reads kept a silent zero on the paths that bring
      no value. No program of the title is known to have that shape: all
      26,084 translate before and after, and the cell runs and looks the
      same (33.0 and 33.1 frames a second before, 33.1 and 32.8 with it).
      **It changes the translator's sources, so the shaders are made anew:
      run the preload again after this one** (PRELOAD SHADERS in the F1
      menu, or `victory.exe preload`; 20 minutes here).
    - **The check runs green again.** Ten places clippy stopped it at had
      come in with merged code (dead code outside the diagnostics build,
      two functions with many arguments, test lines); every pull request
      showed a red check for them.
    - **The sweep of every second says when it holds a frame up** (a line
      of the long frames' kind from 8 ms). In a run of four and a half
      minutes on the test PC: 7 times, 8 to 34 ms, nearly all of it letting
      go of host copies of textures. That tree's open pull request 3502
      measures 23 ms on average for the same sweep on an RTX 4070 SUPER and
      brings it to 2; not carried yet.
    - **One program behind a room at 6 to 12 frames a second**
      ([issue 25](https://github.com/VIctory-Neo/VIctory-Neo/issues/25),
      thefrenchwickler, RTX 4090): the particles' light atlas
      (`ptfx_CS_lightAtlas_Sprite`, `2561af9577c47289`; folded wave64, 100
      wave-wide branches on lane masks, 88 KB of code), one dispatch of
      which held the card for up to 141 ms in a bar. Named in
      `VICTORY_LEAVE_OUT` beside the two left out already, that room ran at
      24 to 25. In the prologue's cell, where it is bound too, leaving it
      out changes nothing: 33.2 and 33.3 frames a second against 33.0 and
      33.1, the still picture within what two runs of one build differ by.
      Not in the default list yet: what the room's lit particles look like
      without it is not established, and the program wants to be made
      cheaper, not dropped.
    - **What the lumps on a swing of the camera are.** Of 163 long frames
      in the cell's room, 105 had the copies of title buffers at 20 ms or
      more (100 to 200 MB brought up to date in one frame, where 46 MB is
      usual), 39 waited 12 ms or more for the card, 16 spent 12 ms or more
      on textures. The thread that prepares the card's work is busy 32.7 ms
      of a 34 ms frame with about eleven submissions waiting behind it, so
      whatever a swing adds comes out as late frames. That tree merged ten
      changes to this path on 29 November (its pull requests 2854, 2814,
      2971, 2604, 2530, 2509, 2116, 2607, 2834, 2795); four apply to Neo
      as they are and six build on code Neo does not have. Not carried in
      this round: it is the next thing to do for the swings.

**What else was measured** for speed on 28 November, method by method, with
frame times: [docs/speed-methods.md](speed-methods.md). In short: on
this PC the frame is no longer the card's (half the pixels to draw changes
nothing) but the title's own main thread and the layer's thread that
prepares the card's work, and where the threads run is worth more than any
switch (nothing pinned: 34.8; as shipped: 39.4).

23. **More on the memory, and where a frame goes on the card** (30
    November). The console this title was made for has 16 GB for everything;
    here the process held 40. What of that is the title, what a PC needs
    beside it, and what is neither:

    - **The title itself is about 11 GB** (its heaps 5 GB, its page pool
      6 GB), as on the console.
    - **A PC needs a second copy of what the card reads**: the console's
      memory is one, the card reads the title's memory where it lies; a PC's
      card has its own. That is the textures on the card (9 GB of its 14)
      and 6 GB of the PC's memory shared with it for buffers.
    - **The rest is neither.** 13 GB are the display driver's shader cache
      files, read once at the start and kept. They are large because the
      translated programs are: NVIDIA's `DXCache` folder holds 57 GB on the
      test PC, about 41 GB of it this title's (16 GB and 4 GB mapped while
      it plays; nine files of 2 GB and three of 1 GB from the preload).
      Then the heaps of the process and of the layer (6 GB; the layer's
      half of it holds 1.35 GB alive), and windows of title memory 2.5
      times what is read in them.

    What was tried on it:

    - **The driver's files taken out of the process by themselves**
      (`VICTORY_CACHE_FILES=1`, off unless asked for): 33,049 to 27,144 MB
      in one run, 16,555 to 737 MB in another, in under a second on a thread
      of its own and with nothing written anywhere, for they are unchanged
      pages of a file. Three runs with a pass every 6 s (111 passes) had the
      frames as without. It is off by default for one run of seven: its game
      stood still 7 s after its only pass and the title ended itself, as it
      does after any long stall. That end is in 3 of 363 runs of those two
      days, on builds without this too, so it is most likely chance; it is
      not known. Windows takes these pages first when memory runs short
      (item 19 does it for the whole process), so nothing is lost by
      waiting for more runs.
    - **Windows of title memory on a finer grid** (`VICTORY_WINDOW_KB=1024`,
      with and without `VICTORY_WINDOW_TAILS=1`): worse. 40.2 and 42.1 GB
      committed where the default has 33: the smaller windows are cut from
      blocks of 64 MiB (88 of them against 13) and the large ones stay.
    - **The working set emptied whenever allowed** (every 30 s;
      `VICTORY_TRIM_MB=60000`): the process between 2 and 17 GB for the
      whole run, 6.4 ms from one frame to the next and 58 frames over 50 ms
      where the same build without has 7.2 ms and 47. So whoever wants the
      process small at all times can raise `VICTORY_TRIM_MB` (20000: handed
      back whenever the PC has less than 20 GB free). (This said at first
      that Windows then writes some 16 GB to the page file in a session.
      Measured the day after, it does not: item 24.)

    **Where a frame's time on the card goes** (the diagnostics build's
    timing run, every command timed by itself, in the prologue's cell,
    scene 1280x720): 24.7 ms a frame in about 6,400 commands. 11.6 ms in
    3,870 indirect draws, 9.1 ms in 2,030 compute dispatches, 2.0 ms in 380
    mesh draws, 1.1 ms in 74 alias copies, 0.7 ms in 187 plain draws. The
    heaviest single command takes 1.7 ms; 1,005 kinds of command are named.
    So the card needs 25 ms for a frame, the thread that prepares its work
    another 25 beside it (item 22), and neither has one thing to take out:
    it is the count of small commands, each of which the console's own
    graphics code runs for next to nothing. (One room is the exception, a
    bar where one program takes up to 141 ms: item 22, issue 25.) What
    helps from here is fewer and cheaper commands: draws and dispatches
    joined, and less waiting between dispatches that write.

24. **The game's memory handed back by its size, a launch that stood still
    and why, and what a smaller PC needs** (30 November). The whole account,
    with the numbers and how each was measured, is
    [docs/memory.md](memory.md). In short:

    - **`victory play` hands back what the game does not touch whenever it
      holds more than 20 GB** (two fifths of the PC's memory on a smaller PC;
      `--keep-memory` leaves it to when the PC runs short, as item 19 does
      it). 6 to 16 GB in memory where it was 40. In the ten seconds after a
      hand-back in the cell there were 2 to 6 frames over 50 ms, where the
      ten seconds before had 9 to 17. Windows keeps what it is handed in
      memory until something else wants the room: the page file's use did
      not move through these runs (2,031 to 2,051 MB before, during, after).
    - **Stand-ins for smaller PCs** (most of this PC's memory locked away):
      with 26 GB free at the start, a 32 GB PC, the heaviest settings ran at
      32 to 33 frames a second as with 64 GB, free memory at 263 MB once
      while the world loaded and one hand-back later at 8 GB. With 12 to
      13 GB free, a 16 GB PC, the Series S profile ran the opening and the
      cell at 37.7 frames a second (36.6 with all the memory), free memory
      down to 144 MB, five hand-backs; the Series X profile does not fit.
      A real 16 GB PC with a page file of 24 GB ran out of commit after 1 to
      3 minutes of chapter 1
      ([issue 26](https://github.com/VIctory-Neo/VIctory-Neo/issues/26),
      Anxwiety, RTX 4060 Ti): the process commits 25 GB on Series S and 33
      on Series X, and the hand-back frees memory, not commit.
    - **A launch that stood still about 100 s in, and the title ending
      itself after it** (`+0x23cf683`). `victory play` now prints where
      every thread is when no frame has begun for ten seconds
      (`VICTORY_STALL_STACKS=0`: not). The first one caught: a thread of
      Direct3D's inside NVIDIA's `NvMemMapStoragex.dll`, the driver's store
      of compiled programs in mapped files, holding the driver's lock, with
      thirteen pipeline threads and one that translates a list waiting for
      it. 2 of some 340 runs before did this, and 3 of some 35 in which the
      working set, the driver's files with it, had been emptied in the first
      minute and a half. So nothing is taken out of the process while
      pipelines are made: for its size after a minute without one, when the
      PC is short after ten seconds, or at once below a third of the line.
    - **Render target aliasing and lazily made depth twins are off by
      default**, as that tree has had them since its commit `4ffb47bb`
      (they left blocks of stale content; `VICTORY_ALIAS_TARGETS=1` and
      `VICTORY_LAZY_TWINS=1` turn them on). Neo had carried the first form
      of both with item 14, on.
    - **Four of that tree's merges on the write watch and the copies**,
      which apply as they are: refused ranges not asked of the kernel again
      for 64 frames (its pull request 2834, 101Leafy), copy ranges made of
      runs of written page parts (2971, Brazzo978), a query for newer
      writes that copies no page records (2795, ghptc), and copies under
      1 KiB by SSE2 moves (2116, OGShotz, for Zen 2). On the test PC the
      walk came out as before with them (7.4 ms from one frame to the next,
      57 frames over 50 ms; without, 7.1 to 7.9 and 60 to 66).
    - **The swings of the camera, further.** A long frame's copies are not
      copies made anew: of 114 MB in such a frame 5 MB were ranges copied
      whole, 71 MB were parts of 70 ranges of 256 KiB and more that the
      title had written, and 39 MB smaller ones; the largest is always the
      same buffer of 182 MB, of which 7 to 29 MB are written in a frame.
      Nor is it the line of submissions: 8, 16 and 32 in it gave 7.0, 7.1
      and 6.9 ms from one frame to the next, where 64 gives 7.1 to 7.9. So
      the title writes two and a half times the memory in those frames and
      each megabyte costs what it always costs. `--smooth` evens that out
      (item 20); making the megabyte cheaper is what is left.
    - **The page file.** Neo makes none and removes none: what the game
      committed is given back by Windows when it ends (37.5, 67.8 and 37.7 GB
      committed in all before, during and after a run). The file's size is a
      Windows setting.

25. **The hand-backs are low-memory mode, and off where the game fits**
    (30 November, later). Item 24 had `victory play` hand the game's
    untouched memory back on every PC. It is an experimental mode now: on by
    itself where less than 48 GiB of memory is installed (the process holds
    up to 40 GB; the stand-ins for 16 and 32 GB PCs did not get through the
    world's load without it), off above, where the game fits and taking its
    memory out can only cost. `victory play --low-memory`
    (`VICTORY_LOW_MEMORY=1`) asks for it anywhere, `--keep-memory` (`0`) turns
    it off anywhere, and the log's first lines say which it is and why. Both
    hand-backs go with the mode, the one of item 19 for a PC that runs short
    too; a line given outright (`VICTORY_TRIM_MB`, `VICTORY_TRIM_SET_MB`) is
    still an ask of its own. On the test PC of 64 GB: off as it starts, no
    hand-back, 32.9 frames a second in the cell, the process at 42 GB; with
    `--low-memory`, on, one hand-back, 32.9.

26. **The hand-backs are on by default again, on every PC** (30 November,
    later still). Item 25 had them on by themselves only where less than
    48 GiB of memory is installed. That rule went by the wrong number: the
    session that stood still for 17 seconds (item 19) was on a PC of 64 GB
    with other programs open, and with item 25 that PC had no hand-back at
    all. Both lines go by what is free and what is held at the time, so they
    do nothing on a PC that has the room and act on one that does not,
    whatever is installed. `victory play --keep-memory`
    (`VICTORY_LOW_MEMORY=0`) turns them off; `--low-memory` is still taken
    and is the default. In the cell they cost nothing measured (32.9 frames
    a second on and off). What stays open is item 24's: memory taken out
    while the display driver makes pipelines made a launch that stands still
    more likely, and the wait that avoids it has few runs behind it yet.

27. **Frame generation without DLSS: `play --fsr <mode>`** (30 November;
    experimental). FSR 3 frame generation ran only together with DLSS here,
    so a Radeon, an Arc or a GTX had none (issue 10). Two things from other
    trees change that. Upstream's c2717306 (AwkGrep256, after Marvisak's pull
    request 2751 there) serves the title's FidelityFX calls with AMD's own
    upscaler for PCs (`amd_fidelityfx_upscaler_dx12.dll`), for FSR 4 frame
    generation on the Series X profile: carried as it is (`--fg-type fsr4`;
    FSR 4 needs a card whose driver gives it, and was not run here).
    caiocpl/victory-low-end runs FSR 3 frame generation on that upscaler on a
    Radeon RX 7600. Neo's own part joins the two: with `VICTORY_PC_FSR=1`
    the layer no longer holds FSR 3 frame generation back for want of DLSS,
    makes it ready once the upscaler has loaded, and takes the title's
    FidelityFX path at the mode's scale on the Series S profile too, as it
    does for DLSS (`VICTORY_PC_FSR_S=0`: not). `victory play --fsr
    <native|quality|balanced|performance|ultraperformance>` asks for it and
    leaves DLSS out; `get-fsr` fetches the upscaler with AMD's other two
    files (85 MB in all, checked against the SHA-256 of the copies tested;
    the first-start offer for FSR 3 with DLSS still fetches only its two).
    Where DLSS runs, nothing changes: the upscaler is used only when DLSS
    does not run. Measured on the RTX 3090 Ti in the cell, DLSS left out as
    a stand-in for a card without it, two runs each (one by switches, one by
    `--fsr`): 2560x1440 from 1280x720, 34.3 and 34.5 frames a second
    rendered, 69 shown (DLSS with FSR 3 on the same builds: 33.2 and 33.1);
    Series S profile at the quality scale, 36.5 and 37.3, 73 to 75 shown
    (DLSS: 37.0). No errors, nothing stood still, and in the cell a part of
    a screenshot differs from the DLSS run's by 16 levels at most (two DLSS
    runs differ by up to 22). Not run on a Radeon or an Arc: that is the next thing to
    find out, from their owners. The F1 menu still shows DLSS as off and the
    Series S scene as 720 with it, whatever `--fsr` set.

Tried on 30 November in the prologue's cell and left out at first: **a cap
on the size of textures on the card** (`VICTORY_TEXTURE_MAX`, from
caiocpl/victory-low-end, there after hexnomad, RAZDA4A and Belobug: the
largest levels of a colour texture are not kept on the card). On the
stand-in for an 8 GB card: without it 38.7 frames a second with 6,135 MB of
the card in use; capped at 1024 texels, 38.5 and 6,219 MB (94 copies capped,
about 213 MB left out); at 2048, 38.3 and 6,317 MB (no copy capped). It is
in the tree since item 29, where a real 8 GB card in the open world showed
what the cell could not.

28. **Every option of `play` and its values in the README; the Series S
    profile no longer starts with a scene as large as its picture** (30
    November). The README said `--fsr <mode>` without saying what a mode
    is. It now has a section, "Launch options": each option with every value
    it takes, the modes of `--dlss` and `--fsr` with the scene's size on
    each profile, which upscaler goes with which frame generation, the
    other commands, and that what the F1 menu saved wins over the command
    line. `play --help` spells the modes out too. For that table every
    `--fsr` mode was run on both profiles with FSR 3 frame generation (the
    cell, RTX 3090 Ti, DLSS left out; rendered frames a second): Series S
    quality 36.5 to 37.7, balanced 39.0, performance 39.8, ultra performance
    41.4; Series X at 2560x1440 native 24.6, quality 31.4, balanced 33.2,
    performance 34.3 and 34.5, ultra performance 37.5; and AMD's upscaler
    with no frame generation, 38.3 (Series S, quality) and 37.2 (Series X,
    performance). One did not run: on the Series S profile `--fsr native`
    stopped the title at its start, 0x80000003 at +0x2219650, three of
    three starts, and so did `--dlss dlaa` there, on this build and on the
    one before `--fsr` (36f19a2c), although the F1 menu offers it as
    "1920X1080 (DLAA)". The launcher now answers quality (1280x720, the
    game's own scene) wherever the Series S profile is asked for the full
    size, by an option or by the saved menu, and prints a line saying so;
    `--set VICTORY_S_FULL_SCENE=1` leaves it as asked, for a PC where it
    does run. The menu still lists the row; choosing it gives 720 at the
    next start. Why the title stops there was not looked into.

29. **What two owners measured on 30 November, carried: AMD's upscaler by
    itself on cards without DLSS, and the texture cap for cards under
    9 GB.** ItzAdoman ran `--fsr quality --framegen 2` on a Radeon RX 6600
    (Ryzen 5 5600, 32 GB) for several hours over one route of chapter 1
    (issue 10): it works, "much smoother in cutscenes and driving", no
    crash. So `--fsr` now starts as `auto`: on a card whose name has no RTX
    in it, AMD's upscaler runs at the quality size once AMD's files are on
    the PC (asked for once, as NVIDIA's are), and `--framegen 2` or F1's
    FRAME GENERATION row then gives FSR 3 frame generation; on an RTX card
    nothing changes, and `--fsr off` leaves the game's own upscaling. Known
    with it: in letterboxed cutscenes the bars' edges smear while the camera
    moves. The same owner ran the branch `texture-max` on that route
    (`--texture-max 1024`, 177 copies capped, about 474 MB left out): the
    median went from 14.6 to 17.3 frames a second, the game stood still
    "not once" while driving fast in the city where it had several times for
    3 to 10 s, and fewer surfaces stayed white; "softer up close: nothing
    noticed". So the cap is in the tree and cards under 9 GB start with 1024
    (`--texture-max 2048` or `--set VICTORY_TEXTURE_MAX=0` for another);
    larger cards are not capped. The F1 menu's DLSS row reads
    "DLSS (AMD FSR IS ON)" while AMD's upscaler runs. Not carried from that
    report: upstream's 05d1c56 for the trees that blink while the boat
    moves. It puts folding back before the other forms where upstream had
    turned folding off; Neo folds first already (`VICTORY_WAVE_FOLDED`), so
    the blinking there has another cause, not found yet.
    **A PC with 16 GB (issue 26).** Anxwiety counted, by the line that asked
    for it, every buffer in the PC's memory that the card shares, on a real
    16 GB PC with an RTX 4060 Ti: the limit there is Windows' budget for
    that memory, half of the PC's (7,111 MB), and at the peak 4,876 MB of
    7,365 MB were the 6 MiB windows of title memory outside buffers, 803 of
    them. Two quick ways out were measured and are not ways out: a finer
    grid (`VICTORY_WINDOW_KB=1024`, their run: the windows came to the same
    4.3 to 4.9 GB, in more pieces), and windows in place
    (`VICTORY_INPLACE=1`, run here: 81 windows of 520 MB could be opened and
    some 1,980 asks could not, their memory being the title's page pool,
    which is views of a section; and the walk ran at 20 frames a second
    where it runs 33, the card reading those windows over the bus). On this
    PC the windows are 1,350 and 8.4 GB on the Series X profile, 63 % of
    their pages ever copied, and 866 of them are kept by descriptor slots
    the title has not written again. What is left is real work: windows
    whose pages exist only where something was asked for, or letting go of
    windows that only slots no draw has shown lately hold, as the texture
    queue does for textures.

30. **List threads by the processor count, and what a profile of the camera
    turns showed** (30 November). The hitches on camera turns (items 18 and
    22) were looked at again, with the sampling profiler over a calm stretch
    and over two full turns of the walk-and-look test (2560x1440, DLSS
    Performance, FSR 3 frame generation, Ryzen 9 9950X3D, RTX 3090 Ti).
    **Fixed, for processors of one group of cores.** The threads that
    translate the title's lists were eight wherever no processors are set
    apart for the layer, which is every processor of one die: every Core, a
    Ryzen 5 or 7. On the test PC, where they are four, each is 80 % busy,
    calm or turning (half of that in `draw::State::tables`). On a stand-in
    for six cores (the title's threads and ours kept to processors 0 to 11,
    four refresh helpers) the walk gave, with eight, three and two of them:
    26.8 and 27.4 frames a second, 28.4 and 26.6, 24.5; frames over 50 ms in
    the minute of turns 406 and 355, 207 and 187, 114; one frame differing
    from the next by 26.6 and 26.0 ms, 19.9 and 19.5, 8.8. So they are a
    quarter of the logical processors now, two to eight
    (`cores::list_threads_of`; `VICTORY_THIN_THREADS` still names a number):
    three on six cores, four on eight, five on a Core i5 of 6+8, eight from
    32 logical processors as before. The RX 6600's owner (issue 10, a Ryzen
    5 5600) counted 2,200 to 5,700 long frames a run with eight.
    **Not fixed: the turns on a fast processor, and why.** A long frame
    there (60 to 70 ms where 30 is usual; 38 to 68 of them in the minute,
    38 to 46 with `--smooth`) sends the same submissions and lists as any
    other (19 of 215; the lines of `victory_gpu::long_frame` say so now), so
    it is one frame's work done slowly, not two frames' between two
    presents: the draw count that doubles in those lines is the translation
    running a frame ahead. What is more in it is title memory to copy: 93 to
    110 MB against 38, in 20 to 28 ms against 7, of which 9 to 24 MB are one
    buffer of 182 MB the title rewrites as the view turns. That is 4 GB a
    second with eight helpers, where one thread copies 8. The profile says
    why: of the helpers' samples in those refreshes a quarter are waits for
    the write tracker's one lock (`watch::guard`, `watch::publish`), a
    `VirtualProtect` is made with it held, a quarter are the checks of the
    9,600 buffer views a frame that copy nothing, and under an eighth is
    copying. The thread that prepares submissions has no one large cost:
    copies on the card 21 %, the refreshes 28 %, sending the lists 12 %,
    asking the write watch 8 %. Tried by switch against it: a shorter wait
    on that lock (`VICTORY_GUARDS_SPIN=60`: 51 long frames and 53 frames
    over 50 ms where the plain runs had 58 to 68 and 53 to 61, no change in
    the time of the copies: the lock is held too long, not woken too late).
    Windows of title memory in place (`VICTORY_INPLACE=1`): 20 frames a
    second where the walk runs 33 (item 29). And the frame's byte budget for
    staging textures, since long frames carry 110 to 165 MB of textures
    where 15 to 20 are usual, and the budget is 384 MiB on a card of 20 GiB:
    with `VICTORY_TEXTURE_STAGE_MB` at 48, 48 and 24, under `--smooth`, 38,
    31 and 27 long frames and 43, 46 and 35 frames over 50 ms, where three
    plain runs had 46, 38 and 39, and 48, 41 and 42. No more than runs
    differ by; and the bursts are still in the long frames, because they are
    not that budget's: they are textures the title wrote, refreshed at the
    submission. Long frames without such a burst are as long as those with.
    The work that would take the turns' time is known and not small: the
    guards' protection changed with the lock not held, or once for all of a
    submission's ranges, and the buffer views nothing reads left out of the
    frame's pass (the marks of item 29). On an Intel Core i5-13600KF, by its
    owner's timeline of an open-world save (issue 33), four fifths of the
    frame's chain is the title's own code and the layer's part about 5 ms:
    there, nothing on the layer's side moves the frame rate much.
    **With `--smooth`,** the way it is played: 46 and 38 long frames in the
    minute and 48 and 41 frames over 50 ms on the test PC (58 to 68, and 53
    to 61, without), one frame differing from the next by 4.5 and 4.4 ms
    (5.9 to 7.4), at 29.1 and 28.1 frames a second (32 to 34). On the
    six-core stand-in with three list threads: 130 frames over 50 ms and
    9.1 ms (about 200, and 19.7, without) at 25.0 frames a second (27.5);
    with two, 134 and 4.9 ms at 21.6.
    **A correction.** The study of caiocpl/victory-low-end (item 27) named
    ray tracing left out with an estimated light as something its base does
    and Neo does not. Neo does: `VICTORY_BVH_MISS=1` (the node test misses,
    what its base calls `VICTORY_RT_MISS`), the passes that only serve rays
    left out (633 a frame in the cell) and the estimate are what `play`
    starts with, for every card. What its base has besides are other forms
    of the estimate's look (`VICTORY_AMBIENT_OUTSIDE`, `_KEY`, `_CELLS`),
    not speed.

Tried on 28 November and left out, for no gain measured: asking the write
tracker about a submission's memory on a helper thread beside its start
(view memory and the kernel's part), reading the pages' last writes with no
lock, leaving out a barrier's wait where no shader ran since the one before
(67 of 694 a frame), `VICTORY_GUARD_HOT`, a core of its own for the
preparing thread, two frames in the line in place of one, more submissions
joined into one (it seemed to bring the dark patch more often: 3 runs of 5).

Also in the tree, off by default: `VICTORY_GUARDS_SPIN=<microseconds>`, a
shorter wait on the write tracker's lock. A profile had the thread that
prepares the card's work asleep behind that lock 2 ms of every 32 ms frame.
With the switch at 40 that thread's time fell by 2 ms in one pair of runs
and by nothing in another, and the frame rate did not move in either: the
graphics card is as close to its limit as that thread is. It is there for
whoever measures on a faster card.

Found with the tree's own tools: its frame line and timing run, its sampling
profiler, and A/B switches that flip while the game runs.

31. **Two pull requests of 30 November: what fills the PC memory shared
    with the card, in every log; the sound's decoder ahead of the helper
    threads.**
    **The census (Anxwiety, pull request 36).** Issue 26 (a PC of 16 GB with
    a card of 8 GB that ends where the world loads) turned on one number
    nobody could see: what of the PC memory shared with the card (DXGI's
    non-local group, 7,111 MB of budget on that PC) the layer itself holds.
    Anxwiety counted it: every upload, read-back and CPU-cached committed
    resource and heap while it lives, by kind and by the source line that
    asked for it (`#[track_caller]` on the buffer makers, Direct3D's
    destruction notifier to take an object off again), a line every five
    seconds on `victory_gpu::memory`, and two fields on the memory lines (the
    process's private bytes, the shared group's use). On that PC it found
    4,876 MB in 803 windows of title memory of 6 MiB each
    (`shadow.rs`, `loose()`), which is what the issue's fix has to shrink.
    `VICTORY_SHARED_CENSUS=0` turns it off. Measured here before it went in,
    on and off in turn in the prologue's cell (2560x1440, DLSS performance,
    FSR 3 frame generation, RTX 3090 Ti): 32.9, 33.0 and 32.9 frames a second
    with it, 32.9 and 33.0 without; the frame time's 99th percentile 42.5 to
    44.5 ms with, 44.2 and 45.6 without. On this PC the same line leads:
    8,050 MB in 1,305 such windows, which its 24 GB card's budget has room
    for.
    **The decoder's priority (mlodyadrian, pull request 37, after the audio
    thread of Wallsy19/scorpion-emu).** The layer's helper threads run above
    normal priority; on a processor of 8 cores without second threads (an
    i7-9700K) they starved the XMA decoder, a voice's ring ran dry and the
    sound glitched, with frame generation and without. The decoder's thread
    now joins Windows' "Pro Audio" class at the highest priority; on that PC
    the glitches were gone, by ear. Upstream fixed the same symptom with the
    plain priority (its issue 1970), so the switch has upstream's name and
    takes both: `VICTORY_XMA_PRIORITY=audio` (what it is unless set) or a
    level from -2 to 2 (upstream's is 1; 0 leaves the thread as Windows made
    it, and the pull request's own `VICTORY_AUDIO_PRIORITY=0` still does the
    same). In the cell on 16 cores it costs nothing that can be measured:
    32.9 to 33.0 frames a second with it, 33.1 without. Not measured: a
    processor of 6 cores, and whether the plain priority is enough on the
    9700K (its owner is comparing the four settings there).

32. **The game no longer ends itself after a long stall** (1 December;
    upstream's fix, carried). The title has a watchdog thread that ends the
    process when its heartbeat has not changed for 30 one-second ticks, by
    a write to address 0 at `+0x23cf683`, which reads as a crash. Under this
    layer a stall that long is usually one the game would get through: the
    driver compiling the world's pipelines, a hand-back of memory at the
    wrong moment (a run of `main` here ended that way on 30 November, 30 s
    after a hand-back at 1.9 GB free), a slow disk. Most of the reports
    titled "VIctory-Neo: Failed" end at that address after a freeze.
    Upstream found the watchdog's own quit flag (bit 0 of the byte at
    `+0x71b6340`; trustno1-coder/VIctory-NVIDIA `aee4c45a`, by icdmkg2, from
    its issue 1428) and sets it, twice a second, only where the image has
    the trap's bytes where they were found. That function is taken as it is
    (`quiet_title_watchdog` in `run.rs`), called in every build.
    `VICTORY_TITLE_WATCHDOG=1` leaves the title's watchdog alone.
    **Tested by making the stall.** In the prologue's cell the layer's
    submitting thread was held still for 40 s from outside
    (`SuspendThread`), so no frame began. `main` before this: ended at
    `+0x23cf683`, 30 s in. With it: the log says "no frame has begun for
    10 s", the thread is let go, and the run goes on to its end with ten
    more frame-rate lines. Without a stall nothing changes: 33.1 frames a
    second in the cell where `main` made 33.2, the picture the same.
    What it does not do: make a stall shorter, or tell a stall that would
    end from one that never does. A game that hangs for good now has to be
    closed by hand (its window, or the Task Manager).

33. **A save from the PS5 version can be brought over** (1 December;
    ported from ScarlettPort, with a fix). Both consoles write the same save
    file (`ASAV`); the Xbox version keeps it in a container with a 296-byte
    header that carries two check values, and lists a slot only when both
    are right. [ScarlettPort](https://github.com/ZigZagBoi1/ScarlettPort)
    (GPL-3.0-or-later) worked that out and wrote an importer
    (`launcher/src/ps5save.rs`, its pull request 824); this is a port of it
    into `crates/victory-gpu/src/ps5save.rs`, fitted to what Neo has:
    - `victory import-ps5-save <file>`, with the game closed;
    - a save file put into `Saves` is listed by F1's IMPORT SAVE beside the
      zips, staged, and put in at the restart (`save_share::apply_ps5`);
    - either way into the first free manual slot, nothing replaced, the
      saves as they are zipped first; an `sdimg_` image, a file cut short,
      the settings file and a full slot list are each refused with the
      reason, in the menu too.
    **The fix.** The original writes the new slot's name and number into
    the file. Tested in the game, in manual slot 1, with an autosave's file:
    untouched it is listed and loads; with the name rewritten, with the
    number rewritten, or with both (the original's way) it is listed and
    the game answers "Couldn't load". So the file is left byte for byte. A
    value in the file at 0x160 may cover those fields; it is none of the
    hashes tried. An import into the slot the save came from changes
    nothing, which may be why the original's one test did not show it.
    **Tested** (1 December, RTX 3090 Ti): the header built for a file is
    byte for byte the game's own, for the three containers of a test save
    folder; a save imported with the command, as the only save there, is
    listed with its name, percentage and date and loads into the prologue's
    cell (33.0 to 33.5 frames a second, the picture as `main`'s); with one
    byte of the check value spoilt the game does not take it and starts a
    new story. 23 unit tests (the format, the slots, staging, the menu's
    lines). **Not tested:** a file copied from a PS5 (none to hand; the
    file used was written by this layer's own game), and the menu's path
    in the game itself, since it writes the backup into the game folder,
    which the tests here leave alone (the staging and the start are unit
    tested). How to get the file out of a console is ScarlettPort's guide:
    [docs/ps5-save-import.md](ps5-save-import.md) links it.

34. **DLSS MODEL: AUTO, and a model name this build does not know is no
    longer the end of the start** (1 December; upstream's commit carried,
    and a fix). The F1 settings are one file for every build of this family
    (`%LOCALAPPDATA%\victory\victory-settings.txt`). Upstream's menu gained
    DLSS MODEL "AUTO (BY MODE)" on 28 November
    (trustno1-coder/VIctory-NVIDIA `dbb16fe1`, by Alxspb: M for performance,
    L for ultra performance, K for the rest, as NVIDIA's own app advises),
    and a player who had picked it there could not start Neo at all:
    `Error: VICTORY_DLSS_PRESET=auto: not one of default, e, f, j, k, l, m`,
    exit code 1, "Failed" (issue 40). That commit is carried, so `auto`
    means here what it means there. And the rule behind the failure is
    changed: a name that is none of the known ones is said on the console
    and in the log, and the default model is used. Tested: a start with
    `--set VICTORY_DLSS_PRESET=auto` and one with a made-up name both reach
    the cell at 33.2 frames a second (2560x1440, DLSS performance, FSR 3
    frame generation; `main` 33.0 to 33.2), the picture as before, the
    first with the log naming model M for DLSS performance, the second with
    the default model and the line that says why.

35. **The start says when the page file is too small** (1 December). What
    Windows hands out is commit: RAM plus page file, less what is in use.
    The process commits about 25 GB on the Series S profile and 33 to 40 GB
    on Series X, most of it as the world loads. Three logs of one reporter
    (issue 38: 32 GB of RAM, an RTX 3080, a page file of under 10 GB) ended
    the same way: the world began to load, the frames stopped, and half a
    minute later the title's own crash handler ran, with 313 to 980 MB of
    commit left and 8.1 to 9.5 GB of RAM free. Nothing in the log named it
    but a line about texture prefetch, and the report read "Failed".
    Now the start reads the commit left (`GlobalMemoryStatusEx`) and, under
    32 GB on Series S or 40 GB on Series X, prints one line (`memory`, and
    a warning on `victory_gpu::memory` in the log): what Windows can still
    give, of how much RAM and page file, what the game takes, and where in
    Windows the page file is set (`crates/victory-gpu/src/commit.rs`). It
    changes nothing else; a PC with room sees no line. With item 32 the
    title no longer ends itself after half a minute of such a stall, but
    the stall is still there until the page file is larger.
    Tested on the test PC (62 GB of RAM, a page file of 60 GB) by having
    another process commit memory without touching it until 34 GB were
    left: the line came, with those figures; a start with 82 GB left printed
    none. The line's wording is unit tested with the reporter's figures.

36. **On NVIDIA cards, four of the console's float operations in the
    card's own forms** (1 December; ported from foxhound). The console's
    `v_max`/`v_min` (which order -0 below +0), `v_med3` and the "legacy"
    products `v_mul_legacy`, `v_mac_legacy`, `v_mad_legacy` (0 times
    anything is 0) were spelled out for every host in four to seven
    operations each. readmet3xt-lab/foxhound's `9b11fac5` writes them, on
    an NVIDIA host only, as the host's FMax and FMin, a minimum of a
    maximum, and a product with one compare of its factors, each form kept
    only where it gives the console's bits on the card; AMD's RDNA cards
    keep the forms they had, other hosts the spelled-out ones.
    `VICTORY_HOST_FLOAT=0` is as before (a set of bits picks some: 1 max
    and min, 2 the legacy product, 4 med3, 16 the legacy zero asked of the
    factors). Ported as it is; its test runs only on an NVIDIA card here
    (on a software adapter the host's own FMax need not order the zeros
    that way).
    **Measured** (1 December, RTX 3090 Ti, 2560x1440, DLSS performance,
    FSR 3 frame generation; `main` and this in turn, each with its own
    shader cache, this one's pipelines compiled by three runs before):

    | | `main` | with the forms |
    |---|---|---|
    | the cell, standing, frames a second | 33.3, 33.2 (33.0 to 33.3 over eight runs of the day) | 33.9, 33.9 (and 33.9 in a run before) |
    | the same, median frame | 29.6, 29.7 ms | 29.2, 29.1 ms |
    | the walk with camera turns, frames a second | 28.3 (27.5 to 28.6 over four) | 28.8, 29.0 |
    | the same, frames over 50 ms in the minute | 50 (35 to 50) | 42, 39 |
    | the same, the card's part of a long frame | 9.0 ms (6.3 and 8.0 in two runs before, 37 in one with a stall of the card) | 5.0, 2.3 ms |
    | the first house, on the couch, frames a second | 28.0, 28.7 (28.4 the day before) | 27.8 to 28.5 over four |

    So a little faster where the card is the limit and the same where the
    layer's own preparing is (the house). Foxhound measured more on an
    RTX 4070 SUPER in a city capture: the title's pipelines from 50.7 to
    40.3 ms of the card in two replays of four, nothing in the other two.
    **The picture:** `host_forms_give_what_the_spelled_out_ones_give`
    passes on the RTX 3090 Ti (every form against the spelled-out one, to
    the bit, over 169 pairs of numbers with zeros of both signs,
    infinities, a number below the normal range and no-number); the cell's
    last screenshots of two runs each differ between the two builds by 1.3
    to 5.6 levels of 255 on average over 8 x 6 parts, and by 2.6 between
    two runs of `main` and 4.3 between two of this. All 25,782 shaders
    translate, with the same 203 exceptions.
    **What it costs: the shader cache is keyed on this.** The first start
    of this build on an NVIDIA card translates every shader again (81 s
    here on 32 threads) and the driver compiles its pipelines again, so the
    first launches are slow until the preload has been run once more.
    (In the house the game sometimes leaves the couch for a cutscene by
    itself, with either build; only runs that stayed are in the table.)

37. **The hand-back looks while nothing is drawn** (1 December). The look
    that hands the process's untouched memory back when the PC runs short
    was made by the submissions' once-a-second sweep. Where the world loads
    the title can go half a minute without a submission, and that is when
    the process is at its largest (45 GB here): nothing looked, and the PC
    ran dry. A run of the day reached 281 MB free with the process at
    46.7 GB and nothing handed back. A thread of its own
    (`victory-memory-watch`, `residency.rs`) now makes the same look once a
    second whenever the sweep has not for two; what is handed back, and
    when, is decided as before. The change was written on 30 November for
    the upstream merge branch and held back from `main`, where one run
    with it ended in the title's own stall crash half a minute after a
    hand-back; since item 32 that stall is waited out, so it can come here.
    **Tested** in the case that ran the PC dry: a start with an empty
    shader cache, so that every shader is translated while the world loads
    (2560x1440, DLSS performance, FSR 3 frame generation, 46 GB free at the
    start):

    | | handed back at | stood still | the cell afterwards |
    |---|---|---|---|
    | `main` | 922 MB free (44.6 to 9.3 GB in 6.2 s) | 27, 23 and 23 s | 21.5 frames a second to the end of the run |
    | with the thread | 1,958 MB free (44.6 to 3.6 GB in 4.7 s) | 39, 27 and 16 s | 33.5 |
    | with the thread, again | 1,734 MB free (44.9 to 5.9 GB in 5.7 s) | 29 s | 33.5 |

    One run of `main` and two with the thread: it shows the look coming
    when the rule allows it (at once below a third of the line, 2,103 MB
    here) and not when a frame happens to be submitted; it does not make
    the load's own stalls shorter. An ordinary run with the thread: 33.6
    frames a second, the picture the same.

38. **A report of slow pipelines, and chosen mesh pipelines prepared at the
    start** (1 December; aboudoux, pull request 41, merged as it came).
    Mesh pipelines with static samplers do not go through the pipeline
    library on disk; on its author's RTX 3090 eight of them took 632 to
    1,854 ms to create on every run. `VICTORY_LIVE_MESH_KEYS=<file>` (up to
    eight recipe keys) makes those before the title starts, on the device
    the game plays on, and reuses them only for the same device, root
    signature bytes, linked shader code, graphics state and depth bounds;
    anything else falls through to ordinary creation. Without the switch
    nothing is prepared. `VICTORY_PIPELINE_WAIT_REPORT=1` logs waits and
    host mesh creations of 50 ms or more with their keys. Its author's own
    measurement: the eight creations and 29 waits gone from play, no gain
    in frames a second (one scene of three slower), one pass each.
    **Here** (RTX 3090 Ti, 2560x1440, DLSS performance, FSR 3 frame
    generation, merged onto `d87137a0`): with no switch the cell at 33.4
    frames a second where `main` made 33.6 and 33.8 in the same hour (one
    build's repeats spread from 33.4 to 33.9), the picture the same; its
    four tests pass, the hardware one included.
    **What the report showed here is another thing than on its author's
    PC.** In a walk through the cell: 17 slow mesh calls, twelve of them
    23.6 to 34.4 seconds, all twelve returning within one second. With the
    eight slowest keys named: one was in the pipeline book and was
    prepared, in about 30 ms, where it had taken 34.4 s the run before; the
    other seven are not in `known-pipelines.bin`. In that run ten other
    keys took 29 to 38 s and returned together. So on this PC these are
    not creation times: they are calls waiting behind the display driver
    as the world loads (`docs/memory.md`, "A launch that stands still":
    the driver's store of compiled programs holding its lock), whichever
    pipelines are in flight then, and naming eight cannot remove it. The
    report is the first thing that put a number on it.
    Open: why seven of eight keys the report names are not in the book.

39. **A mirror's view no longer loses its light for a frame** (1 December;
    ported from ScarlettPort). A mirror's reflected view is given the
    light around by a pass of the layer's own (item 8, the stand-in for the
    title's traced light). The pass needs the colour texture that the
    view's mask draw named, and took it only when the frame counter still
    had the same value at the view's sky draw as at the mask draw. Both
    were read when our threads translated the draws, which is later than
    the title's calls and several lists at a time, so the counter had
    sometimes moved on: the pass was skipped and the mirror showed the
    sun's light alone for that frame, a dark flicker. Found and fixed in
    ZigZagBoi1/ScarlettPort's pull request 839 (GPL-3.0-or-later), on code
    that came from here: the title's frame at the moment it binds one of a
    mirror's pipelines is written into the recorded stream, and the mask
    and the sky are matched by that frame (the same, or one apart; the
    sky's own list's mask first). Ported with its tests and its log line
    (every five seconds while a mirror's sky is drawn: how many were given
    the light and how many were left without). One line of its test is
    left out (it checks a repeat filter this tree does not have), and
    `VICTORY_MIRROR_FRAME=0` is added: the tie as it was, to tell the two
    apart.
    **Measured** in the walk through the cell, whose mirror comes into
    view (1 December, RTX 3090 Ti, 2560x1440, DLSS performance, FSR 3
    frame generation, one build, the switch off and on):

    | | mirror views drawn | given the light | left dark |
    |---|---|---|---|
    | the tie as it was, two walks | 78, 80 | 77, 77 | 1, 3 |
    | by the title's frame, two walks | 78, 77 | 78, 77 | 0, 0 |

    The cell, standing: 33.8 and 34.0 frames a second with it where `main` made 33.6 and 33.6
    in turn, the picture the same; 36 of 36 mirror views lit in one such
    run.

40. **A barrier on a depth texture waits for both of its twins** (1 December;
    sub-north's fix, found for this tree by gtport646). A depth-stencil
    texture has two host twins that shaders write through unordered
    access: the stencil plane's and, since the tiled lighting writes its
    material classes that way, the depth plane's. A UAV barrier the title
    records is on the whole texture; the layer put it on the first twin
    alone. So `CS_Tiling_Generate_Opaque` could read classes that
    `CS_GenerateMaterialMasks` was still writing, or the frame before's,
    and the deferred lighting shaded tiles with the wrong class: the dark
    patch with blocky edges on the cell's left wall that this list's README
    had as "cause not found" since 28 November. gtport646 named the cause
    and the fix on issue 3: sub-north/Subsystem `664d7ec6`, "Wait for a
    depth plane's twin in a UAV barrier". It applies to this tree as it is
    and is taken so, with its test (a UAV barrier on a 16-bit depth-stencil
    texture names both plane twins).
    **Measured there** (gtport646, RTX 4090, the cell): the patch in 2
    launches of 5 before, 0 of 12 and later 0 of 13 after.
    **Measured here** (RTX 3090 Ti, 2560x1440, DLSS performance, FSR 3
    frame generation): the cell at 33.5, 33.7, 33.5 and 33.6 frames a second with it where `main`
    made 33.5 and 33.8 in turn, the picture otherwise the same, 630 tests passing.
    The patch itself is too rare here to count out: 1 clear case in the 30
    cell runs of the day before the fix (`victory-tools`' own count of dark
    parts on the wall's strip in the last screenshots), and 0 in 5 runs
    with it. That is no proof by itself; the cause and the other PC's
    count are.

41. **The PS5 save import takes what an unmodified PS5 can give** (1 December).
    Item 33's importer wanted the readable save file, and the only way to
    one that its notes knew was a console with custom firmware. There is
    another: earthonion's Garlic tools decrypt a PS5's saves through
    volunteers' consoles ([GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
    copies them off an unmodified PS5 over the network, garlicsaves.com
    decrypts them), and what they give is a zip of the console's own files.
    The importer now takes that zip as it comes, from the command
    (`victory import-ps5-save <zip>`) and from `Saves` through F1's IMPORT
    SAVE:
    - every story save in it (`sdimg_SAVEDATASARC0003/SARC0003`), the
      autosave (the start of the 2 MB `sdimg_sce_sdmemory/memory.dat`) and
      a save kept inside a tool's wrapper (`chives.dat`), also in a zip
      inside the zip;
    - of several copies of one slot the console's main copy, its backup
      copy (`sce_bu`) only where the main one is damaged;
    - each into the next free manual slot, all of them or none (too few
      free slots are said before anything is written), the saves as they
      are zipped first, nothing replaced.
    **The value at 0x160 is known now**, and with it why item 33's fix was
    needed: it is the header's own check value, the game's hash over the
    header with those four bytes zero, seeded with 0x4BF672ED (worked out
    by alfizari in GTA-6-Save-decrypt; read here in Noamb15's
    gta6-ps5-to-victory, whose source also gave the zip's layout). The file
    ends in a keyed code over header and data. A header with the slot
    rewritten fits neither, which is the "Couldn't load". The check value
    is now verified on import (a damaged or edited file is refused with
    that reason); the keyed code needs the title's key, which this project
    does not carry, so the file is still never changed.
    **Tested** (1 December): the rule gives the stored check value for the
    three files of a test save folder and not for one with its slot
    rewritten; a zip laid out as Garlic Save Manager's export (an autosave
    at the start of a 2 MB `memory.dat`, another as its backup copy, the
    profile file, an encrypted image) imported with the command gives the
    main copy without its padding, byte for byte, and the game lists and
    loads it (the cell, 33.0 to 33.6 frames a second). The whole
    `victory-gpu` suite passes (633, twelve of them the import's).
    **Not tested:** a save that came from a PS5. Its header says platform 1
    where an Xbox file says 2, and that cannot be changed here without the
    key. ScarlettPort reports one such save loaded as it was; Noamb15's
    converter rewrites it with the key and is the tool to use if that
    turns out to matter, and for taking a save back to the PS5.

42. **On NVIDIA cards the world's load no longer stops for half a minute**
    (1 December). The prison cell came up, and then for 1 to 38 seconds
    nothing new could be drawn: the cell at 1 to 24 frames a second with
    hundreds of draws a frame left out, often no frame at all for ten
    seconds and more, then the game went on. The stacks the layer prints
    after ten seconds without a frame (nine runs of that day) all had the
    same thing: one of Direct3D's "D3D Background Thread"s inside NVIDIA's
    `NvMemMapStoragex.dll`, at one instruction, every pipeline thread and
    the threads that translate the title's lists waiting on the driver's
    lock behind it.
    **What it is.** NVIDIA's driver keeps what it compiled in files of its
    own (`*.nvph` in its `DXCache` folder), mapped whole into the process:
    for this title two of 16 GB each on the test PC. When its store opens
    such a file it walks every record of it with a CRC32 check and builds
    its index (the loop that instruction is in), and it does so holding
    the driver's lock. Making the device opens one of the two. The other is
    opened by the first task of the runtime's background work (the driver
    compiling shaders again on those background threads), and that task
    comes when the world's pipelines are first made, in the cell. By then
    the load has filled the memory and the file is no longer in Windows'
    cache of files, so the check reads all of it from the disk by page
    faults at about 0.45 GB a second: 34 s in the run in which a watch of
    the mapping showed it, the file going from 0.8 to 15.8 GB
    in memory over exactly the time the pipelines waited. Those 16 GB also
    ran the PC short of memory and set off a hand-back.
    **The fix:** the background work is switched off on NVIDIA's cards
    (`ID3D12Device6::SetBackgroundProcessingMode` with
    `DISABLE_BACKGROUND_WORK`, which `VICTORY_D3D12_BACKGROUND=0` did since
    November as an experiment). That file is then never opened.
    `VICTORY_D3D12_BACKGROUND=1` leaves the work on; other cards are left
    as they were (not measured).
    **Measured** (RTX 3090 Ti, driver 616.92, 2560x1440, DLSS performance,
    FSR 3 frame generation, float forms on, a full preload):

    | | background work on (before) | off (now) |
    |---|---|---|
    | the cell: the longest frame in the two minutes after it is first drawn | 1.3, 6.8, 11.3, 28.1 and 38.3 s (0.2 s once, in the run right after the preload, when the file was still in Windows' cache) | 0.20, 0.22, 0.22, 0.22, 0.24 and 0.25 s |
    | the walk with camera turns: the longest frame of the load | 26.0 and 22.3 s | 0.28 and 0.23 s |
    | the walk: frames a second, long frames, frames over 50 ms | 27.5 and 28.8; 30 and 42; 36 and 55 | 28.4 and 27.7; 21 and 26; 34 and 38 |
    | the cell standing, once loaded: frames a second | 33.7, 33.6, 33.9, 33.5, 33.8, 33.8 (33.72) | 33.5, 33.5, 33.3, 33.5, 33.5, 33.5 (33.47) |
    | the cell standing: median frame, and the 99th percentile | 29.5 ms, 42.0 ms | 29.4 ms, 43.7 ms |

    **What it costs:** standing still in the cell about 0.25 frames a
    second (0.7 %) and 1.7 ms at the 99th percentile, in six runs of each;
    the median frame is the same. Whether the shaders the driver would have
    compiled again in the background make a longer session faster is not
    known. The picture is the same (the wall and the hair in all twelve
    cell runs).
    **Not changed:** making the device opens the other file and checks it
    the same way. On a cold start that is about 25 s at the start of every
    launch (in the launcher's own `victory shader-model` question, and
    again, from Windows' cache by then, a few seconds in the game). The
    files grow with every build whose shaders change (the driver keeps the
    old ones), so this check gets longer over time; NVIDIA's control panel
    has a setting for the size of its shader cache.

43. **A PC short of commit: the room is asked for at the start, and a
    refusal no longer ends the game at once** (1 December; issue 42).
    Issue 42 (a laptop with 32 GB, an RTX 5070 Laptop GPU, started through
    VILauncher): the game ran 30 s at 60 frames a second and closed with
    the title's own breakpoint (0x80000003). The launcher's summary found
    "out of memory" in the log. Only the log's last lines were sent, but
    they read like item 35's PC: Windows had no commit left (RAM plus page
    file) when the world began to load. Since item 32 such a PC no longer
    stands still for half a minute first: the first allocation refused ends
    the game at once, wherever it was asked for.
    **Reproduced here** by holding the game's process alone to 16 GB of
    commit (a job object with a limit per process; nothing else on the PC
    is held: `victory-tools/jobcap.py`). The world's load ran into it each
    time, and the game ended somewhere new each time: the layer's own
    allocation ("memory allocation of 53520 bytes failed", then 0xC0000409),
    a stack overflow in the display driver's error path (0xC00000FD), or the
    card's device removed (0x887A0005), with hundreds to thousands of
    refused buffers before it (`0x8007000E`).
    **What is done now** (`crates/victory-gpu/src/commit.rs`):
    - **The room is asked for at the start.** Where less commit is left than
      the game takes (32 GB on Series S, 40 GB on Series X), the layer asks
      Windows for it before the title runs: memory committed and never
      touched, in steps of 512 MB, until enough is held (or nothing more
      comes for five seconds), then let go. A page file that Windows
      manages, the default, grows when commit asked for runs past its limit,
      and stays grown until Windows restarts; so the world's load then finds
      the room. No RAM is taken: pages never touched are only promised. A
      page file of a fixed size does not grow; then the warning says so, as
      before. `VICTORY_PAGEFILE_GROW=0`: not asked.
    - **A refused commit of the title's own memory is asked again**
      (`XMemVirtualAlloc`, where the title's breakpoint came from): every
      100 ms for up to 20 s, while Windows grows its page file. It is said
      once, in the window and the log, in plain words with the figures
      ("Windows has no memory left to give the game: ... MB left to commit
      ..."), again when the memory came back, and again if it did not. A
      refusal with plenty left is said and not waited for. Diagnostics
      builds do the same for every allocation of the layer's, in the
      allocator that counts them. Release builds keep Windows' heap as it
      is: an allocator of their own that did this was tried, measured 0.12
      frames a second under `main` in four alternating cell runs (and the
      build without it 0.05 under in two, so within what `main` itself
      moves between sessions), and it does not save the game anyway, as the
      next paragraph says.
    - **The start's warning reads "little left to commit for the game"**:
      the words VILauncher takes for Windows' commit, whose advice is the
      page file's. "Out of memory" sends its users to a lower render scale,
      which does not help here.
    The display driver's own allocations cannot be asked again: a refusal
    in there broke the device even when the layer's came back (one run:
    memory back after 3.2 s, the game on, then "device removed" 12 s
    later). That is why the room is asked for at the start, before the
    title has a device. With a page file of a fixed size nothing comes:
    the start then waits five seconds for nothing and warns, and the load
    ends as before (tried with a limit that never rises: the warning, then
    "memory allocation of 214032 bytes failed" at the load).
    **Tested** with the limit emulating a page file that Windows grows (16
    GB, raised to 60 GB three seconds after the process reaches it), the
    Series S profile, DLSS quality, the prison cell:

    | | `main` (9230ed46) | this |
    |---|---|---|
    | at the start | 15 GB left: the warning | asked for: 15 GB left, 58 GB 3.5 s later |
    | the world's load | 6,446 refusals, ended (stack overflow) | no refusal; the cell at 39 to 41 frames a second to the end of the run |

    Without a limit (this PC, with about 100 GB left to commit) nothing is asked for, and the speed is the same: the cell at 33.5 and 33.5 frames a second where `main` made 33.5 and 33.6 in turn with it, the picture the same, no longer load.
    **Not known:** that issue 42 is this (its log will say: the `memory`
    line at the start); and how a real page file grows under this asking:
    it was emulated, not done to this PC's own page file, which has room.

44. **A package copied in part is named at the start, not a crash** (1
    December; issue 45). The game stopped 0.2 s in with 0x80000003 at
    +0x1ce6e13, the title's own check that an archive it opens at its
    start is there; the log said nothing of why, only "title 00000000".
    **Reproduced** with a folder of links to this PC's package without
    `anim.rpf` and `MicrosoftGame.Config` (the package itself untouched):
    the same exception, at the same address, through the same eleven
    frames as the report. Without only the manifest the game played on
    (title id 00000000, its saves in a folder of that name), so the
    archive is what stops it. The title looks for its archives through a
    call the layer passes to Windows, so nothing was logged for it.
    - **The package's layout is checked at the start.** The packaging
      tool leaves `layout_*.xml` next to the executable; it lists every
      file of the package (104 for build 1.0.2.1, all present here). The
      ones not there are named in a `package` line, and when an archive
      (`.rpf`) is among them the start stops with that message instead of
      the crash: "the game's package is incomplete: 2 of the 104 files the
      package's layout lists are not in ...: anim.rpf, MicrosoftGame.Config
      ...". `--set VICTORY_PACKAGE_CHECK=0` runs it anyway. Without a
      layout file nothing is checked.
    - **A missing or unreadable `MicrosoftGame.config` is said** in a
      `manifest` line (the title then runs as 00000000), and the file is
      read as UTF-16 too when it has that byte-order mark.
    **Tested:** the copy without the two files stops at the start with the
    message (before: the crash); this PC's whole package starts as before
    (no new line, two minutes of play with the 1440p line).

45. **The two "pipeline creation methods that are not implemented" are
    said for what they are** (1 December; issue 44). Device methods 0x1c8
    and 0x218 are `DeserializeGraphicsPipelineStateX` and
    `DeserializeComputePipelineStateX`: pipelines the console's driver
    compiled and the title cached. Their warning said "the title goes
    without this pipeline". **Measured** in the prison cell with the
    pipelines the title makes counted beside them: every 0x218 call was
    followed by a compute pipeline made through the creation methods
    (2,048 calls, 2,100 made); the 0x1c8 calls come as a run of more than
    8,192 at the world's load, before the title makes its 50,467 graphics
    pipelines from its shaders. A diagnostics build's reasons for every
    dropped draw: all of them left out on purpose (ray tracing, and the
    `VICTORY_LEAVE_OUT` list), apart from one dispatch at the load. So the
    refusal costs nothing on the screen, and the line now says so at INFO,
    with the pipelines made so far. Upstream's loading of the compute ones
    (`VICTORY_DESERIALIZE_COMPUTE`) made the scene grey, so the title's own
    path is kept.
    - **The frame line counts the structure builder's stages as left out
      on purpose.** The 340 to 350 draws a frame "dropped without a host
      pipeline" were all stages of the ray-tracing structure builder, which
      is off; the line now reads "976 of all these left out on purpose"
      where it read 633, and the two left are the `VICTORY_LEAVE_OUT` ones.
    - **A driver that refuses to switch its background shader work off
      says so**, with its error code (driver 621.24 did, in issue 44;
      616.92 here takes it). It was developer mode, not the driver: item 51.
    **Tested** in the cell against `main` (c97b1d86), one run each, the
    1440p line: 33.3 to 33.9 frames a second against 33.1 to 34.0, the new
    lines in the log, no others changed.

46. **DLSS model K by default on RTX 20 and 30 cards** (2 December). With no
    model named (`VICTORY_DLSS_PRESET` unset, F1 > DLSS MODEL "BY CARD"),
    an RTX 20 or 30 card, or one of their workstation parts (Quadro RTX, RTX
    A), gets model K; other cards keep NVIDIA's default. NVIDIA's default
    takes the DLSS 4.5 models in Performance (M) and Ultra Performance (L),
    whose extra tensor work wants FP8, which those cards lack. **Measured**
    on the RTX 3090 Ti, 3840x2160 output from 1920x1080, the prison cell:
    DLSS's own time on the card 3.56 ms a frame with the default, 1.83 ms
    with K (timing runs; that time had been billed to the depth of field's
    composite before it, which the timing has no mark between), 28.6
    against 29.6 frames a second (one run each). The card is told by its
    name, as frame generation's check tells the 40 and 50 series apart; a
    name with no "RTX" is not one. F1 gains NVIDIA DEFAULT (NVIDIA's choice
    on any card); a model named anywhere wins as before. The start's log
    says which model was taken and why. The picture: K is the model NVIDIA
    recommends for Quality and Balanced; in Performance it is a little
    softer than M from a small scene. Owners of RTX 40 and 50 cards have
    not measured M against K yet; their default is unchanged.
    **Tested** on the RTX 3090 Ti in the prison cell, the configurations
    users report (victory-tools' matrix), `main` against this, one run each
    (world frames, median):

    | Flags | `main` | this |
    |---|---|---|
    | `--series-s --dlss quality` | 38.7 | 38.6 |
    | `--series-s --dlss performance --framegen 2 --fg-type fsr` | 37.6 | 38.3 |
    | `--series-s --dlss ultraperformance --smooth`, 8 GB textures | 35.8 | 36.0 |
    | `--res 1440 --dlss performance --framegen 2 --fg-type fsr --smooth` | 33.5 | 34.3 (the last 14 lines; medians are held rates) |
    | `--res 4k --dlss performance` | 27.9 | 30.0 |
    | `--res 1440 --dlss quality --fps 30` | 30.0 | 30.0 |

    No run closed or stalled with it (one `main` run stood 70 s in the third
    row and was made again). The pictures differ by no more than two runs of
    `main` do (mean absolute difference 1.7 to 4.0 of 255, 8.3 between two
    `main` runs). DLSS off and AMD's upscaler take no path this touches.

47. **A bench beside Mandy and SandBar** (2 December; no change to the
    program). One command per run for Neo, Mandy (99a29d10e) and SandBar
    (e8d65e5a) on the same save and scenes, the same checks before a run and
    one summary line after it; scripts outside the repository, the method in
    [parity.md](parity.md). The window of a standing run is the same span of
    the scene for every build: the 90 s from 70 s after the first world
    frame, past the save's opening cutscene (60 to 66 s in every run read).
    **Measured** so far: earlier runs read again with it move 0.3 frames a
    second at most at the median, and most of their frames over 50 ms were
    the cutscene's (Neo, 8 cores: 11 of 3,088 frames in the window against
    165 of 4,647 with the old one). SandBar starts and preloads (25,789
    shaders in a minute), but the harness's memory guard stopped both of its
    starts before the world (working set 41.4 GB, and 42.2 GB still rising,
    with 38 to 42 GB free before the start); it was not started a third
    time that night, so it has no row yet, and its ideas are judged by
    porting them into Neo behind switches. The timed table of Neo (9ad502e1)
    and Mandy was run on 2 December, every run valid: at 1440 Neo 35.6, 36.2
    and 36.8 frames a second (three runs, 1.2 apart) and Mandy 33.9 and 35.7
    (two runs, 1.8 apart), so no difference between the two shows at 1440;
    on 8 cores Neo 34.4, Mandy 35.4 (single runs); at 4K Neo 30.3 and 30.6
    (Mandy has no 4K output); Neo's walk 31.4. Differences under about 2
    frames a second between single runs are not differences. Mandy's working
    set is 10 to 12 GB smaller than Neo's. Two runs of Neo differ in the
    picture by about 2 of 255 (1.8 to 2.0, no part over 6 levels).

48. **A census of the memory the copies' work lies in** (2 December;
    diagnostics builds only, `VICTORY_REGION_CENSUS=1`, off by default; a
    release build has none of it, and with the switch off a diagnostics
    build keeps nothing and reads no clock for it). The frame line says how
    long refreshes, guards, askings, sends up to the card and the card's
    passes take; the census says in which memory: the shader-visible
    descriptor heaps, the title's 185 MiB reservation of 32-bit graphics
    memory cut as the title asks for it (the lead of 10 + 1 + 27 MiB, the
    47 MiB write-combined part, the 100 MiB cached part, and each of its five
    parts on a line of their own), the pool (the largest committed
    write-combined allocation of 1 GiB or more), the arena (the first
    placeholder of 4 GiB or more with a GPU protection bit), the title's
    other placeholders and other memory. In the game a descriptor heap of
    38 MiB covers the reservation's whole lead, so the "heap" row is the lead
    and the "reservation lead" row stays 0. Up to four lines each second
    beside the diagnostics' own, `key=value` per region, and a layout line
    when the layout changes (with what could not be kept for want of a
    slot); `censum.py` (outside the repository) reads them inside the bench's
    window, checks their sums against the log's own counts, prints how much
    of the frame line's parts the census covers and reads three gates. Times
    shared out are estimates and the lines say so: a flush's wall time by
    the steps' time, an asking's by the bytes asked, sends by bytes, passes
    by their bytes (hash passes by their pieces), and the time of a step or
    guard call that crosses a region's edge by the bytes it refreshed there
    (by its range's bytes when it copied nothing). After
    SandBar-developer/VIctory-SandBar 77722f79 (refreshes and guards by
    region) and d8275266 (the copy counter), GPL-3.0: the ideas only.
    **Measured** (build 688645ee, standing at 1440 in the bench's window,
    three runs with the census on and three with it off; numbers in
    `docs/memory.md`): every sum check within 0.1 % (guard faults, blocks
    made read-only, kernel askings, MB refreshed); the shared times cover
    the frame line's refreshes whole, 86 % of the submission's asking and
    58 % of "for copies in the card's memory" (1.9 ms a frame of that part
    is neither sends nor passes and is in no region's row). It costs 0.8 ms
    of the submitting thread's preparing a frame (25.4 against 24.7 ms).
    The layout is as the title asks (185 MiB, parts 10 / 1 / 27 / 47 /
    100 MiB "as the title asked", a heap of 38 MiB over the lead, a pool of
    2,199 MiB, an arena of 24 GiB, nothing left unkept). Gates: G-d no (the
    47 MiB part 0.20 to 0.24 ms of the submitting thread, 0.11 to 0.12 ms
    by MB, against 3.0; 0.79 MB in the heaviest turning frame against 10;
    `VICTORY_PORT_CONSTANTS=1` takes 7.61 ms off against the census runs,
    6.84 ms against the flag-off runs, and the world falls to 23 frames a
    second with it), G-c go (521 faults and stores a frame in other
    placeholders; the arena has none, and its guard share of 0.76 to
    0.84 ms at 1440 and 1.01 ms at 4K against 1.0 does not show the arena's
    own level), G-b reopen (the pool 4.73 to 4.91 ms). Known limit: refresh
    steps can run inside another step on one thread (a thread waiting for a
    long copy's parts takes other work from the shared queue); the census
    keeps one step per thread, so the outer step's time then holds the inner
    steps' and its bytes and guard time are lost. It is not counted how
    often; the counts and bytes do not depend on it, the times of the rows
    with long copies do. The first round's build (aabdcaa5) booked a step's
    time at its first byte and cost 2.45 ms a frame; it read the same three
    verdicts. A release build has none of it (the text "region census" is
    not in its executable; 36.8 and 36.5 frames a second against main's
    35.6 and 36.4, and the picture within main's own run-to-run difference).
    The census's tests need `--features diagnostics`.

49. **A package file whose bytes do not decompress is named** (2 December;
    [issue 31](https://github.com/VIctory-Neo/VIctory-Neo/issues/31)). A
    DirectStorage request that fails now names the file it read
    (`file=...` on the `dstorage: request failed` line; before, only the
    offset and sizes). When a zlib stream from a package file does not
    inflate, one error line a file says the file is probably damaged and to
    copy it again: on a console the title's own bytes always inflate, so the
    file differs from what was shipped. In issue 31 two requests at the same
    offsets of `levels.rpf` failed in every run, and the game then read a
    null object at `+0x4f28e0f`; the same two chunks of this PC's copy
    inflate to the 4,384 and 2,224 bytes the requests ask for. BCPack
    failures are named but not called damage (they could be our decoder's).
    Test `a_stream_that_does_not_inflate_names_its_file_once`; a prison-cell
    run of the release build: 36.8 frames a second, no failed request, the
    picture within main's own run-to-run difference.

50. **Less of the PC's memory in use at the peak, experimental:
    `VICTORY_MEMORY_SAVER=1`** (2 December; off by default; NVIDIA cards).
    Neo's peak working set was 10-11 GB above Mandy's, and that is the
    display driver's shader cache file for `victory.exe` (16 GiB on the test
    PC, read whole when the device is made), not memory the layer commits
    ([docs/memory.md](memory.md), "Where the difference to Mandy is", with
    the table). The umbrella turns on one part, usable by itself on any
    card; a value set by hand (`0` included) always wins:
    `VICTORY_CACHE_FILES_EARLY=1` takes the driver's files out of the
    process 5 s after the first sweep once no pipeline was made for 5 s
    (the existing `VICTORY_CACHE_FILES` pass waits 90 s and a quiet
    minute), again 30 s after a pass that gave back 512 MB or more, and also
    from the memory watch while nothing is submitted. Under the umbrella it
    is left out on other cards and where the driver's background shader work
    stays on (a driver that refuses the switch, issue 44, or
    `VICTORY_D3D12_BACKGROUND=1`): the stalls after early passes in November
    were that work. One start-up line on `victory_gpu::memory` names what is
    on, what is left out and why. `VICTORY_LIMITED_RAM=1` (a test aid, not
    under the umbrella) gives a bigger PC the fixed settings of one of 32 GB
    or less; the hand-back's lines and the rules that go by free memory stay
    the PC's own. Measured beside main c85b5fd2 (prison cell, RTX 3090 Ti,
    63 GB, build 3700d591; 10 runs with the switch, none with a crash, a
    stall print or a lost device): at 1440 the peak working set 29.7-30.7
    GB against 40.6-41.8 (Mandy 30.5), the PC's lowest free memory 14.1-14.6
    GB against 3.3-4.1, the pass 18 to 22 s after the start in 1.2-1.4 s,
    no hand-back for a PC that ran short. What it costs on this PC: peak
    commit 39.4-39.9 GB against 37.1-38.1 and 1.2-1.5 GB more shared memory
    for the first six minutes (with 12 GiB free the layer keeps idle windows
    of title memory five minutes; equal at 480 s); 35.2-35.8 frames a second
    against 36.3-36.7 in the bench's window and 36.8-36.9 against 36.9 from
    three minutes in the world on (under 16 GiB free the sweep lets go of
    host textures, and the hand-back for the process's size falls in the
    window); 4K the same (30.4, 30.5 against 30.4, 30.5); with
    `VICTORY_TEXTURE_POOL=0` and `VICTORY_TEXTURE_MAX=1024` 36.0 and 36.7
    against 37.2 and 36.7, with 7 and 10 frames over 50 ms in the window
    against 2 and 1. With the switch off: 36.5 against main's 36.5 at 1440
    and 30.5 against 30.5 and 30.4 at 4K, the same windows and commit, no
    line of the saver. The picture within main's run-to-run difference in
    every pair; the cutscene's faces change between screenshots 4 s apart.
    Not measured: a real PC of 16 or 32 GB, AMD and Intel cards, another
    PC's driver file, sessions over 8 minutes. **Built with it and taken
    out again: the stream bound** (`VICTORY_STREAM_BOUND=1` with
    `VICTORY_WINDOW_KB=256` and `VICTORY_WINDOW_TAILS=1`; commit 8aadcd2e, a
    port of SandBar-developer/VIctory-SandBar e4142045 and 9de6e35f,
    GPL-3.0; reverted in 3700d591): a mesh's vertex stream read through a
    root view copied up to the next texture in use, not its 4 MiB cell and 2
    MiB on. In its one run beside main it committed 39.8 GB against 37.7
    and held 14.2 GB of shared memory against 13.4, in 17,004 pieces of 256
    KiB against 1,600 windows. What a second try needs: a stream ask takes
    a window that already holds its range (`lookup(address, len, true)`, the
    rule of `find_any`), since each stream address named a window of its
    own and one model's memory was copied many times; index entries of
    textures leave when the title frees or unmaps their memory, not only
    when the resource goes (a stale start cuts a stream short); a root UAV
    and a root SRV at one address outside title buffers share one copy
    again; the bound stays idle on the 4 MiB grid, where it can only add a
    second window. Tests: the umbrella's rule and line, the cards it is left
    out on, the early schedule, the next pass, the limited PC.

51. **The driver's background work is switched off only in Windows'
    developer mode, and the log says so** (2 December). Item 42 turns the
    driver's background shader work off on NVIDIA cards
    (`SetBackgroundProcessingMode` with `DISABLE_BACKGROUND_WORK`), and
    item 50's memory saver was left out wherever that switch was refused.
    Issues 44 and 50 had it refused on driver 621.24 (`0x887a002d`), and
    item 45 put that down to the driver. It is developer mode: Microsoft's
    documentation of `D3D12_BACKGROUND_PROCESSING_MODE` gives that mode
    only in developer mode; the test PC has it on, and with it switched off
    for one run (d2_cold_devoff, then on again) its driver 616.92 refused
    the switch with the same `0x887a002d`. So most players never had the
    work off. What it costs with the work on, the cell at 1440, bin\lm2
    (main's code): one freeze of 0.5 to 0.7 s a few minutes into the world,
    nearly all of it waiting for the card (four runs of four: 734 and 730
    ms with the driver's files in Windows' cache, 492 and 717 ms with them
    taken out first; none in the runs with the work off, whose longest
    frames were 46 to 53 ms), the frame at the world's load 1.7 to 4.0 s
    against 1.8 to 2.4, frame rate the same (36.1-36.7). No half-minute
    stop came in these runs. **Changes:** where the switch is refused and
    developer mode is off, the log warns: `the driver keeps its background
    shader work on: Windows lets a program switch it off only in developer
    mode, which is off on this PC ...`, with where to turn it on and that it
    is the player's choice (`crate::tdr::developer_mode` reads
    `AllowDevelopmentWithoutDevLicense`). With developer mode on and the
    switch still refused, the line is as before. **The memory saver's
    umbrella is for NVIDIA cards whatever that work**: with the work on,
    the early pass added no stall (d2_bgE1 warm: 36.1 frames a second, the
    same 730 ms freeze; d2_cold_bgE1 cold: 36.6, 717 ms, the load's frame
    1.7 s, peak working set 33.6 GB against 41.0 and lowest free memory
    10.5 GB against 3.4 in the cold run of main, d2_cold_off1).
    **Measured beside it, not changed: windows of title memory in card
    memory the CPU maps** (`VICTORY_WINDOWS_BAR_MB=3072`, off by default;
    Mandy's launcher sets it on PCs under 48 GB). The windows are what fills
    the memory a 16 GB PC's card may share (half the RAM, about 7.5 GB:
    issue 50 ended at 7,456 of 7,475 MB, 5,730 MB of it windows). Series X
    1440 on the 24 GB card: shared memory at most 10.0 GB against 13.1, the
    lowest free memory 6.3 GB against 3.2, 36.8 frames a second against
    36.5, no frame over 50 ms. On a stand-in for issue 50's PC (Series S,
    `--card-mb 8100`, `VICTORY_VRAM_BUDGET_MB=7127`), two runs each: shared
    7.5-7.8 GB against 9.9-10.8, 37.5 and 39.0 frames a second against 38.4
    and 38.2, but 51 and 72 frames over 50 ms in the window against 4 and 2,
    the textures with about 1 GB less of the card (2,185 MB of copies
    against 3,177; new textures wait). The process's private memory is the
    same either way, and so is Windows' commit (44.3 GB against 44.7 GB more
    than before the start, at 1440): Windows charges commit for card memory
    too, so it does not help a PC short of commit (issues 47, 49, 53).
    (That was Series X. On Series S the commit was 1.6 to 3.4 GB lower with
    it: item 52.)

52. **The commit asked for at the start covers what was measured, and a
    16 GB PC with a 12 GB card keeps windows in the card's memory** (2
    December). Measured first, on the RTX 3090 Ti in the prologue's cell:
    the rise of Windows' committed bytes from before the start to the most,
    in GiB, which is what the start compares with what is left.

    | Profile and card | Runs | Rise |
    |---|---|---|
    | Series X 1440, developer mode on | w_x_main2, dm_on | 43.6, 44.1 |
    | Series X 1440, developer mode off | x_devoff_c1 | 43.2 |
    | Series X 4K, developer mode off | x_devoff_4k1 | 44.7 |
    | Series X 1440 with `VICTORY_MEMORY_SAVER=1`, developer mode off | dm_off_saver | 45.8 |
    | Series S, an 8 GB card's budget | w_s8_main1, 2 | 29.8, 28.9 |
    | Series S, a 12 GB card's budget | s12_main1, 2, 3 | 31.6, 32.9, 32.8 |
    | Series S, the whole 24 GB card | s24_main1 | 33.6 |

    The start asked for 40 GiB on Series X and 32 on Series S (item 43), so
    a PC that had just that left could still run out by up to 5 GiB later in
    the load: issues 47 and 49 (32 GB, a Radeon RX 9070 XT) ended out of
    commit after 13 to 24 minutes. **It asks for 46 and 35 now**
    (`crate::commit`), with a page file Windows manages grown to that before
    the title runs. Where it cannot grow (a fixed size), the warning names
    the size that would do on that PC: the page file there and what is
    short, rounded up to 4 GiB (issue 38's PC: 20,480 MB), where it said
    32,768 MB for every PC; the line said when the commit runs out all the
    same repeats that size (40,960 MB when the start had room).

    **Windows of title memory in card memory the CPU maps, by itself on a
    PC of 16 GB with a card of 12 GB or more on the Series S profile**
    (`VICTORY_WINDOWS_BAR_MB` unset: 3,072 MB where the budget of the PC's
    memory shared with the card is under 10,240 MB and the card's own budget
    is 10,752 MB or more; `crate::shadow::default_windows_bar_mb`). Item 51
    measured it on Series X and on an 8 GB card's budget; issue 48's PC
    (16 GB, an RTX 3060) is a 12 GB card, so it was measured with one's
    budget too (`--card-mb 12000`, `VICTORY_VRAM_BUDGET_MB=11229`, Series S
    1440, the build of main e48222a2, alternating):

    | | With it (s12_bar1-3) | Without (s12_main1-3) |
    |---|---|---|
    | Shared memory at its peak | 7,157, 8,552, 7,363 MB | 10,033, 10,635, 10,434 MB |
    | Shared memory once the world had loaded | 5.7 to 6.5 GB | 8.3 GB |
    | Frames a second (median) | 41.0, 39.9, 40.3 | 39.8, 38.3, 39.5 |
    | Frames over 50 ms in the window | 3, 31, 2 | 4, 1, 3 |
    | Commit's rise | 29.5, 31.3, 29.6 GiB | 31.6, 32.9, 32.8 GiB |

    The second run put fewer windows in the card (they go there only while
    a fifth of the card's budget is free, so how many do depends on when
    textures came in), and its long frames came two minutes into the world.
    A 16 GB PC allows about 7.5 GB (issue 50: 7,475 MB); the stand-in has no
    such limit, and issue 50's PC got past the cell, where the stand-in for
    it (item 51) shows about 10 GB, so the figures say how much room is won,
    not where a real PC stops. On Series X the peak stayed over that with it (10.0 GB),
    and with an 8 GB card's budget it cost textures and stutter (item 51),
    so neither gets it by itself. Without Resizable BAR the card has no such
    memory (`GPUUploadHeapSupported`, said at the start as `card memory the
    CPU maps supported=`), and the windows stay where they were.
    `VICTORY_SHARED_BUDGET_MB=<n>` is a test aid: the shared budget taken as
    that, for this choice only. The README's quick start now has the
    Windows settings this depends on (page file, Resizable BAR, developer
    mode).

    Checked in game with the change's build: with the 12 GB card's budget
    and `VICTORY_SHARED_BUDGET_MB=7475`, the default said so at the start
    and the shared memory's peak was 7,223 MB, 40.2 frames a second, 4 over
    50 ms (cw_s12_def1); Series X with the defaults 36.5 and 36.5 frames a
    second against main's 36.1 to 36.7 that evening, the picture as main's
    (cw2_x1, cw2_x2); and in a job whose per-process limit of 34 GiB stood
    in for a PC short of commit, the start asked for 35,840 MB, could not
    get it, and said so with the page file to set. (The first build kept
    the decision's slow part inline in the windows' ask and ran 36.0 frames
    a second twice. Three interleaved rounds in one hour showed no
    difference: main 35.7, 36.6 and 35.8, that first build 35.8, 36.4 and
    36.3, this one 36.0, 36.0 and 35.8, the submit thread's time a frame
    overlapping in all three; main alone ran 35.7 to 36.7 that day. The
    slow part is out of line all the same.)

53. **Forty-seven outside changes, read twice and measured** (3 December).
    avt0m4t48 sent 74 pull requests (#54 to #128) in about five hours. They
    were reviewed as one batch:

    - **Security first.** A pattern scan over all 74 diffs found no change
      to a manifest, the lock file or CI, no hidden or bidirectional
      characters, and no network, process, registry or DLL calls; the one
      build-script change (#59) only hashes files. Then seven reviewers read
      every added line, and four more read the 46 that could go in again,
      asked to find what is wrong (Python models of main's code checked #97
      over 300,000 inputs, #54 over 1,600 layouts, and #60's ten golden
      values). Nothing malicious; 46 of 46 correct.
    - **Merged:** 31 changes to the per-frame paths (1b694143..a95327cb) and
      16 diagnostics, tooling and start-up changes (a95327cb..1cff63fa),
      each with the author's commit kept, and review commits: #68 and #101
      failed clippy as sent, #102 and #103 combined, #54's benchmark example
      left out, #75's doc comment. The 31 were measured as one stack,
      interleaved with main in the prison cell at 1440: 36.7, 36.7 and 36.7
      frames a second against 35.8, 35.7 and 36.5, the submitting thread
      24.2 to 24.3 ms a frame against 24.8 to 25.7, translation 88.3 to 88.8
      ms of CPU a frame against 90.7 to 94.0, the picture as main's. Series S
      on an 8 GB card's budget and the walk with frame generation stayed
      within main's own spread. #121 is a real fix: under a job's memory cap
      the start no longer probes for 5 s.
    - **Held** until an update that needs a new preload anyway: #55, #59,
      #62, #84, #92, #122 and #123 change the translator's fingerprint, so
      merging any empties every player's shader cache; #66, #70 and #72
      change the preload. Every shader in the title translated with them is
      byte-identical to main's (25,782 entries, and the 1,710 a game start
      translated at its own settings), and a full preload with them made all
      88,610 pipelines, none failed.
    - **Closed** 11 (no gain to measure, or replaced by another); six asked
      about (#64, #69, #88, #90, #107, #111); #129 to #131 wait for the
      author's next batch. CONTRIBUTING.md asks for changes bundled by area,
      each with a measurement or a failing test.
    - **Why they had no CI:** GitHub holds the workflow runs of a new
      outside contributor's pull requests until a maintainer approves them,
      and 59 of the 79 expired unapproved. `title-labels.yml` did not start
      on them either: GitHub restricts `pull_request_target` on public
      repositories unless an Actions policy allows it.

    **A check of the launch options on this PC afterwards** (RTX 3090 Ti,
    64 GB, the prison cell; main with items 54 to 56, which change nothing on
    such a PC), against the build before the merges where it says "before":

    | Options | Frames a second | Frames over 50 ms |
    |---|---|---|
    | Series X 1440, DLSS performance | 36.7 | 0 |
    | 4K, DLSS performance | 30.6 (before: 30.5) | 117 (119) |
    | 1440, FSR 3 frame generation, `--smooth` | 33.0 (before: 25.0, see below) | 20 (51) |
    | Series S, DLSS quality, frame generation, `--smooth` | 36.8 (36.9) | 1 (4) |
    | Series S, `--s-1440`, DLSS quality | stopped at its start before item 56; 38.5 with it | 3 |
    | `--fsr quality` | 26.4 (no AMD upscaler file here: the title's own, said at the start) | 102 |
    | `--dlss off` | 26.4 | 103 |
    | `--res 1080to1440` | 34.0 | 22 |
    | `--low-memory` | 35.8 | 0 |
    | `--keep-memory` | 36.5 | 3 |
    | `--texture-max 1024` | 36.6 | 0 |
    | `--fps 30` | 30.0 | 0 |
    | `VICTORY_MEMORY_SAVER=1` | 35.8 (peak 30.4 GB) | 2 |
    | `--framegen 2`, type auto | 33.5 (DLSS frame generation not supported here: FSR 3) | 36 |
    | `VICTORY_INDIRECT_MERGE=1` | 36.4 (0 of 4,244 indirect executions a frame could join) | 2 |
    | The walk with camera turns, frame generation | 31.7 | 63 |

    No errors in any run, and the pictures as before where a run of the
    build before the merges stands beside it. The only kinds of warning no
    earlier run had say what the table says: DLSS frame generation is not
    supported on this card (`--framegen 2` on auto), and AMD's upscaler file
    is not here (`--fsr quality`).

    Open, seen once in that check and in older runs of other builds: 20 to
    25 seconds in which every other frame takes about 500 ms, all of it
    outside the submitting thread, then back to normal. The build before the
    merges with FSR 3 frame generation did it here; no run of today's main
    did. It looks like a wait with a 500 ms timeout in the title's code.

54. **A PC of 16 GB with a card under 9 GB keeps windows in the card's
    memory** (3 December). `victory play` starts such a PC on the Series S
    profile with `VICTORY_WINDOWS_BAR_MB=2048` and
    `VICTORY_TEXTURE_ROOM_PERCENT=80` (`small_pc`; the saved menu and `--set`
    still win; `--ram-mb` stands in for the PC's memory as `--card-mb` does
    for the card's). Such a PC ends at the budget Windows gives the memory a
    card shares with the PC, half of the PC's (about 7.1 GB), which the
    windows fill (item 52 left 8 GB cards out). The owner of issue 26's PC
    (Ryzen 7 7700, 15.5 GB, RTX 4060 Ti 8 GB, Resizable BAR, Series S, DLSS
    Quality, `--smooth`) set those two by hand and played 35.9, 20.3 and 8.4
    minutes (the last two closed by the owner), the shared memory's peak 6.2
    to 6.9 GB, where the defaults ended after 2.5 to 3; with 1.5 GB of
    windows and the textures at 94 %, 15.5 minutes. What ends such a run now
    is a respawn, which adds 0.6 to 0.9 GB of windows within seconds.

    On a stand-in here (the RTX 3090 Ti held to an 8 GB card's budget,
    `--card-mb 8100 --ram-mb 15500`, two pairs against main): the shared
    memory's peak 7.7 and 7.8 GB against 9.9 and 9.9; 38.4 and 38.8 frames a
    second against 37.0 and 38.0; but 51 and 55 frames over 50 ms against 13
    and 17, and textures left without room: the posters and photos on the
    cell wall stayed missing. The stand-in has 64 GB, so it shows only that
    cost; on a 16 GB PC the alternative was the end of the run.
    `--set VICTORY_WINDOWS_BAR_MB=0 --set VICTORY_TEXTURE_ROOM_PERCENT=94`
    goes back.

55. **A preload on its own translates as the game's starts do** (3
    December). A translation's cache key holds the values of the switches
    that pick its form (`shader_cache::KEYED`, and `VICTORY_EARLY_DEPTH`).
    `play` sets three of them by default (`VICTORY_BVH_MISS=1`,
    `VICTORY_NAN_SCRUB=1`, `VICTORY_EARLY_DEPTH=1`), and a preload started
    from `play` (F1, `--preload`) inherits them, but `victory preload` run on
    its own, as the README's step 4 says, did not: it translated every
    shader and made every pipeline under a key the starts never ask for. A
    full preload into an empty cache made all 88,610 pipelines, and the
    start after it found none of its 3,291 shaders there and translated them
    all again. `preload` and `shaders` now take `play`'s defaults for those
    switches where the environment doesn't set them, before anything else
    runs (as `play` sets its own), and say so in their first line. After a
    full preload with that (88,610 made in 1,315 s, none failed), the start
    found 3,234 of its shaders in the cache (55 not) and loaded the
    preload's pipeline library.

56. **`--s-1440` is held to the upscaler's performance share** (3 December).
    The Series S profile with a 2560x1440 picture starts only with the
    console's own 1280x720 scene, the upscaler's performance share of the
    picture (the README said so). `--series-s --s-1440 --dlss quality`
    stopped at its start, 0x80000003 at +0x2219650, on main and on the build
    before the merges. Like a Series S scene as large as its picture, it is
    now held there: DLSS or AMD's upscaler at another mode runs at
    performance, and without an upscaler the picture stays 1920x1080, with a
    `note` line at the start; `--set VICTORY_S_FULL_SCENE=1` leaves it as
    asked. With it the same options started and ran at 38.5 frames a second.

57. **The card's memory by part, in the log** (3 December;
    [issue 10](https://github.com/VIctory-Neo/VIctory-Neo/issues/10)). Every
    five seconds, beside the texture queue's room line: `the card's memory
    by part: N MB in use = ... MB texture copies + ... MB render targets and
    textures the host writes + ... MB copies of title memory + ... MB free in
    texture blocks + ... MB the rest` (the layer's own buffers, the
    upscaler, frame generation, the swap chain, the driver's). On an RX 6600
    with FSR 3 frame generation the room line said 6,957 MB in use, 1,691 MB
    of it texture copies: the floor the queue always allows textures, a
    quarter of the budget, so new textures waited for the rest of the
    session, and the line did not say what held the other 5.2 GB. On the
    8 GB stand-in here (the RTX 3090 Ti held to a 7,127 MB budget, Series S,
    FSR 3 frame generation): 5,969 MB = 2,427 texture copies + 1,335 render
    targets + 995 copies of title memory + 0 free + 1,212 the rest. On the
    whole card at 2560x1440: 15,122 MB = 10,093 + 1,660 + 2,183 + 18 +
    1,168. The counts are the ones the room test and the copies' line keep
    already.

58. **The particle light atlas runs as two half-waves, with the held outside
    batch** (3 December; a new preload;
    [issue 25](https://github.com/VIctory-Neo/VIctory-Neo/issues/25),
    [pull request 52](https://github.com/VIctory-Neo/VIctory-Neo/pull/52)).
    `ptfx_CS_lightAtlas_Sprite` and `_Trail` are 64-lane compute programs
    with 129 registers a lane. On cards with 32-lane waves they were folded
    (two console lanes to a host lane): 258 registers a lane, past the 255 an
    NVIDIA thread has, so the driver spills inside their loop over every
    light of every particle. In a bar of "Welcome Home" one dispatch held an
    RTX 4090 for 141 ms (thefrenchwickler: 6 to 12 frames a second, 24 to 25
    with the program left out); in clubs the RTX 4090 of pull request 52
    waited 35 to 75 ms a frame for the card at 8 to 15 (Kajcsi); upstream
    measured 13 to 135 ms of card time a frame indoors on an RTX 5070. Their
    wave operations are a min, a max and an OR of the lanes' light words, and
    each lane then takes only the lights of its own bits, so each 32-lane
    half doing them alone gives every lane the same lights: the half-wave
    form is exact for them. Upstream's 38c1d10a (nyxctura), carried as it is;
    Kajcsi brought it here first, in pull request 52. `VICTORY_WAVE_FOLDED_SKIP`
    unset is `lightAtlas`; set it empty to fold them again. Where those
    rooms' particles are few, the cell and the walk on the RTX 3090 Ti, the
    frame rate and the picture are unchanged: at 2560x1440 36.5 and 36.8
    frames a second against 36.5 and 36.1, at 4K 30.1 against 30.1, the walk
    32.8 against 31.8; the hair whole and the wall clean in every run.
    With it, the ten commits of the outside batch held for an update that
    needs a new preload anyway (avt0m4t; pull requests 55, 59, 62, 66, 70,
    72, 84, 92, 122 and 123): the decoder and the DXIL writer allocate less,
    the pipeline book is read and written with fewer copies, the preload's
    watchdog wakes when its reader ends, each precompile reports its cache
    outcome as it happens, and the translator's test-only files are out of
    the cache's fingerprint. Every translation comes out as before: all 25,689 programs of
    `shaders.rpf` translated with and without them give the same bytes, and
    against the build before this update only the light atlas pair differs.
    A full preload with it, with the pipeline book of earlier runs in an
    empty cache: 88,610 pipelines made in 874 s (the five without a host
    pipeline are the compute programs that never translate), 15,607 of the
    15,608 loading and slow ones in the library; the first start after it
    made 1,617 more pipelines as it ran (35.2 frames a second), the second
    ran at 36.6.
    **The first start after this update translates every shader again: run
    the preload once more.**

59. **A folded program reads the joins of its lane masks** (3 December, in the
    evening's update with item 60; a new preload; upstream's b8f365ad by Peter Großmann, as
    Kajcsi fitted it to this tree in
    [pull request 52](https://github.com/VIctory-Neo/VIctory-Neo/pull/52)). In a
    folded program a lane mask joined from two paths and read after the join
    was never marked as read, so its value was not carried there; in
    Kajcsi's measurement a loop counter that hung on it never moved, and the
    folded light atlas ran every small wave to the loop's limit, 60 to 80 ms
    of the card a dispatch (that program no longer folds: item 58). Thirteen
    translations change: the character shadow masks
    (`shadowmask:CS_GenerateShadowMasks` and its hair and ray-traced forms),
    four of the volumetric light's programs, the two
    `scattering_transmittance_system` gathers and two particle updates. In
    the cell here (RTX 3090 Ti, 2560x1440): 37.1 and 37.0 frames a second
    against 37.2 and 34.7 (that run reached the world late), the walk 30.7
    against 31.2; the picture by numbers within the runs' own differences,
    the hair whole, the wall clean, and a still frame of each the same to the
    eye. No gain here: the cell's shadow masks are not the card's limit.

60. **The outside batch's last pull requests, measured** (3 December, evening;
    a new preload with item 59). In the cell on an RTX 3090 Ti, each against
    its own off switch or the build without it, runs interleaved:
    - **Pull requests 69, 130, 88 and 64** (avt0m4t): the frame meter counts
      only the presents Windows accepted; the descriptor heaps are bound from
      an array, not a vector; only the checked part of the texture recheck
      list is kept; a shader several threads ask for at once is translated
      once. 36.8 and 36.8 frames a second against 37.0 and 37.0, inside the
      day's spread; from an empty shader cache the world was there at 57 s
      against 79 s (one pair).
    - **Pull request 52** (Kajcsi): a draw no longer waits for a pipeline the
      driver has to compile, nor behind busy workers
      (`VICTORY_PIPELINE_WAIT_COMPILES=1` and `VICTORY_PIPELINE_WAIT_FREE=0`
      wait as before); `victory warm --waited`; movie plane fills read
      without the remapping lock (`VICTORY_PLANE_NO_WAIT=0`: they wait); the
      submitting thread gets a core of its own on processors of one kind
      (`play` keeps it off: `VICTORY_SUBMIT_CORE`). From an empty shader cache
      the first minute of the world was the same either way (9 and 10 frames
      over 100 ms against 10 and 6; no pipeline was waiting to be made at any
      reading, the driver's own cache being warm here), and the loading
      screens and the cell's lamps were all there. Its sweep behind the
      flights is in but off unless `VICTORY_SWEEP_AHEAD=1`: on the 8 GB
      stand-in each such sweep took 31 to 43 ms of the submitting thread
      against 0.4 to 2.5 ms plus 10 to 15 ms of settling, and frames over 50 ms
      went from 3.2 and 4.1 to 6.8 and 7.4 in a thousand (an 8-minute run with
      a sweep every half second lost no card). Not taken: the windows' own
      line on the card (39.4 against 40.6 frames a second over three pairs on
      the Series S profile with 3 GB of windows in card memory).
    - **Pull requests 129, 131, 111 and 107** (avt0m4t): counters kept per list
      and per kind, and the frame-rate line's words: "on the GPU" is now "ms
      submitting/settling wall time" (what it always measured), the dropped
      draws are "direct draws or dispatches" with "pipeline jobs
      outstanding". Pull request 90 (timeline captures) was left out: it no
      longer fits the recorder as it is now.
    - Not taken: upstream's order for the fold (`docs/wave64-folded.md`).
    The final check of this update, on its own build: the whole workspace's
    tests (1,569), a fresh full preload (88,610 pipelines in 902 s; the start
    after it found every shader in the cache), and the whole launch-option
    matrix of 2 December, one run each, with no error in any: 36.6 frames a
    second at 2560x1440 (36.7 the night before), 30.3 at 4K (30.6), 34.4 with
    FSR 3 frame generation (33.0), 37.1 Series S with frame generation (36.8),
    39.5 `--s-1440` (38.5), 37.3 `--texture-max 1024` (36.6), 37.0 with the
    memory saver (35.8), the 8 GB and 16 GB stand-ins 37.8 and 39.0 (37.0 to
    38.8), the walk 30.7 (31.7).
61. **A guarded texture that stays as it is is hashed less often** (4
    December; no new preload). A texture in view memory is guarded, and was
    hashed every eighth frame all the same, for a write its guards cannot
    see. In the prologue's cell that was 19 to 20 MB hashed every frame with
    none of it changed, in the walk 15 to 23 MB, and in three runs the hash
    found no change the guards had not seen. Read in place it costs 0.3 ms a
    megabyte. Each turn that finds a texture as it was now doubles the frames
    to its next: 8, 16, 32, then 64 (`VICTORY_TEXTURE_HASH_MOST`, a power of
    two from 8 to 512; 8 is every eighth frame, as before). A write the guard
    sees starts the texture over, and so does a change it did not see, which
    keeps it hashed at every check for a while as before
    (`VICTORY_TEXTURE_HOT`). Measured on an RTX 3090 Ti with a Ryzen 9
    9950X3D, 2560x1440, DLSS performance, the same exe with the most at 8
    and at 64, interleaved: texture refreshes 5.3 to 5.6 ms a frame (all
    threads) against 1.4, the submitting thread 23.6 and 24.9 ms a frame in
    its submissions against 22.6 and 21.9. In frames a second: the cell on
    all cores 37.2 and 37.0 against 37.4 and 37.5; on a stand-in for six
    cores (the process kept to twelve logical processors) 36.1 and 37.1
    against 37.5 and 37.5, and the walk there 31.4 and 30.2 against 31.5 and
    32.0. The picture is the same (hair, wall, the brightness grid no further
    apart than two runs without it). What it costs: a texture that had stayed
    as it was and is then written in a way no guard sees shows the change up
    to 64 frames late, once, where it was up to 8. Found with a timeline of
    the submitting thread's flushes, each of which waits for its longest job,
    and a sampling profile; on this PC the cell's frame is the title's own
    threads, so most of what is saved shows only where our threads and the
    title's share processors.

62. **Six cores: four threads translate the title's lists, not three** (7
    December; no new preload). From twelve logical processors on (or twelve
    of the layer's own) at least four, so a six-core processor gets four;
    every other count is as it was. Item 30's cut from eight to a quarter of
    the processors was measured on six cores at full speed, where the walk's
    long frames came from too many threads. Slower cores turn that round. A
    stand-in for a slower six-core processor (six cores of the Ryzen 9
    9950X3D at the power plan's 80 % processor state, about 3.4 GHz, where a
    fixed loop takes 1.5 to 1.6 times as long as at full speed; meant to be
    near a Ryzen 5 5600, not measured against one; RTX 3090 Ti, 2560x1440,
    DLSS performance) found the three
    translating threads busy all of every frame. The prologue's cell with
    three, four, five and six: 25.7, 25.9 and 26.4 frames a second, 28.6 and
    28.9, 30.2, 30.1. The walk with camera turns and frame generation, the
    same exe, interleaved with `VICTORY_THIN_THREADS`: three 19.9 frames a
    second with 471 frames over 50 ms in every 1,000; four 22.0 and 23.8 with
    154 and 87; five 23.9 and 24.2 with 85 and 67 (19.4 and 279 for a second
    three, whose PC ran short of memory, as did one with five). The same six
    cores at full speed: 32.1 and 31.6 in the cell with three, 33.3 and 34.8
    with four. Five did a little better again on the slow cores; it is not
    the default until it is measured on full-speed six cores, where item 30
    found more threads to bring more long frames
    (`--set VICTORY_THIN_THREADS=5` to try it). The walk's screenshots are
    no further apart across thread counts than two walks with the same.

63. **The newer resource description is 64 bytes, as Direct3D's is** (9
    December). `GetResourceAllocationInfo2` (device method 0x360) took its
    descriptions as the plain description (56 bytes, with 4 of padding after
    `flags`) followed by the sampler feedback mip region: 72 bytes. Direct3D's
    `D3D12_RESOURCE_DESC1` puts the mip region right after `flags` (byte 52)
    and is 64. With one description the answer was right, the leading fields
    lining up; with two or more, every description after the first was read
    from the wrong place, eight bytes further on for each, and the read ran
    8 x count bytes past the title's array. The fields are flat now, with
    compile-time checks of their places (flags 48, mip region 52, size 64),
    and a test that packs two descriptions 64 bytes apart (a buffer and a BC1
    texture) with mip words no field has. Found by reading macbox-gdk
    (srt54558/macbox-gdk, a macOS project from the same code,
    GPL-3.0-or-later), whose commit 6514d02 fixes the same stride; the layout
    is Direct3D's, so the two come out alike. Not known: whether the title
    ever asks with two or more descriptions at once. The same commit's change
    to the BC7 dictionary reading is already in Neo (the table reader takes
    all 32 words; its test is checked against Microsoft's decoder). Checked at
    2560x1440, DLSS performance, the prologue's cell, full speed, interleaved
    with main: 36.5 and 36.8 frames a second on main, 36.5 and 36.6 with the
    change (36.7 in its warm-up); no errors; the screenshots no further apart
    than two runs of one exe (the largest region of a 4x3 brightness grid
    differs by 1.6 of 255 between main and the change, 0.3 and 1.7 between
    runs of the same exe).
