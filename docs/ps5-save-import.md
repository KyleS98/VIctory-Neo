# Bringing saves over from the PS5 version

Story saves of the PS5 version of the game can be continued here. Both
consoles write the same save file; only the wrapping around it differs, and
Neo makes that wrapping. This is for your own saves from your own console.

Three steps: get the saves out of the console **decrypted**, import them,
load one.

## 1. Get the decrypted saves

The console keeps each save as an encrypted image (`sdimg_...`). Nobody but
a PS5 can open those, so a PS5 has to do the decrypting. There are three
ways, and the first needs no modified console.

**An unmodified PS5 (no jailbreak): Garlic.** earthonion's tools do this
through other people's consoles that volunteer for it:

- [GarlicTransfer](https://github.com/earthonion/GarlicTransfer) copies the
  save containers from your PS5 to the PC over your own network (the
  console's Data Transfer protocol) and decrypts them. Its own words: an
  alpha release, research software; downloading was exercised on firmware
  13.60 and on one 14.22 console. It needs a free account at
  [garlicsaves.com](https://garlicsaves.com/).
- [garlicsaves.com](https://garlicsaves.com/decrypt) decrypts an encrypted
  save you upload, for your PS5 account ID.

Know what that means before you use it: your encrypted save and your
account ID go to that service, and neither it nor this project is anything
of Sony's. Only GarlicTransfer's download direction is needed here; its
upload direction, which its own notes say can overwrite or remove saves on
the console, is not.

**A PS5 with custom firmware: Garlic Save Manager.** BROWSE, the three dots
beside Grand Theft Auto VI (`PPSA38500`), **Export All Decrypted**, Download.
You get `PPSA38500_saves_dec.zip`. ("Export All Saves" gives
`PPSA38500_saves.zip`, which is still encrypted and cannot be used.)

**A PS5 with an FTP server running during the game.** ScarlettPort's guide
and script copy the save in the moment the game has it open:
[docs/PS5_SAVE_IMPORT.md](https://github.com/ZigZagBoi1/ScarlettPort/blob/main/docs/PS5_SAVE_IMPORT.md),
steps 1 and 2. You get single files named `SARC` and four digits.

What you end up with, any of the three ways:

```
PPSA38500_saves_dec.zip
└── PPSA38500/
    ├── sdimg_SAVEDATASARC0000/SARC0000     a story save: one folder a slot
    ├── sdimg_SAVEDATASARC0001/SARC0001
    ├── sdimg_sce_sdmemory/memory.dat       the autosave (2 MB; the save is at its start)
    ├── sdimg_SAVEDATAPlayer/ ...           the PS5 profile (not imported)
    └── sdimg_sce_bu_.../                   the console's backup copies
```

or one file of a few hundred kilobytes whose first four letters are `ASAV`.
**Do not unzip, rename or edit anything**: the zip is taken as it comes, and
a save file that was changed is refused by the game.

## 2. Import

Every save in the zip goes into the **next free manual slot**. Nothing is
replaced, and your saves as they are are zipped first. There are fifteen
manual slots; if the zip has more saves than you have slots free, nothing is
imported and you are told so.

**With the game closed:**

```
victory.exe import-ps5-save C:\path\to\PPSA38500_saves_dec.zip
```

(or the path of one `SARC` file). It answers with what went where, for
example `Imported "Gear Up" into slot 2, "Slam Dunk" into slot 3`, and where
the zip of your saves as they were went (`save-backups` in the game's data
folder under `%LOCALAPPDATA%\victory\data`).

**From the game:** put the zip (or the file) into the `Saves` folder beside
`game_scarlett_master.exe` (F1's EXPORT SAVE makes that folder; make it by
hand if it is not there), then F1, IMPORT SAVE, pick it, Enter twice. The
game restarts with the saves in free slots; the log says which (a line
starting "PS5 save import"). The zip of your saves as they were goes into
`Saves`.

Neo must have been played once before, to the first autosave, so that its
save folder exists.

Of several copies of one slot in the zip, the console's main copy is taken;
its backup copy only where the main one is damaged. The PS5's autosave
comes in as a manual slot too, so your own autosave here is never touched.

## 3. Load

In the game: Game, Load Game. Each save is listed with its own name,
percentage and date. Load one, then save once in the game: from then on it
is an ordinary save of this PC.

## What was tested, and what was not

Tested here on 1 December 2026 (RTX 3090 Ti, the Series X build):

- The header built for a save file is, byte for byte, the header the game
  itself wrote for that file (all three containers of a test save folder).
- The rule for the file's own check value (below) gives the stored value
  for all three of those files, and not for one whose slot was rewritten.
- A zip laid out as Garlic Save Manager's export (an autosave at the start
  of a 2 MB `memory.dat`, another as its backup copy, the profile file, an
  encrypted image), imported with the command: the main copy is taken
  without its padding, byte for byte, and the game lists it with its name,
  percentage and date and loads it (the prologue's cell, 33 frames a
  second, the picture as ever).
- With one byte of the header's check value spoilt, the game does not take
  the save and starts a new story.

**Not tested here: a save that came from a PS5.** The files used were
written by this layer's own game and laid out as the console's. A real PS5
file differs in one field of its header (the platform: 1 on PS5, 2 on
Xbox), and its last 32 bytes are a keyed code that covers that header, so
it cannot be changed here and is not. ScarlettPort reports one real PS5
save (11 %, game version 01.002.001) loaded as it was. Noamb15's converter
(below) rewrites that field and the code with the title's key, and reports
real PS5 saves loaded that way. If the game lists your save and then says
"Couldn't load", please say so in an
[issue](https://github.com/VIctory-Neo/VIctory-Neo/issues): that would be the
case in which the field matters after all.

## Another tool, and the way back to the PS5

[gta6-ps5-to-victory](https://github.com/Noamb15/gta6-ps5-to-victory)
(Noamb15, MIT) converts the same Garlic zip into a zip for F1's IMPORT SAVE,
keeping the PS5's slot numbers and replacing the saves that are there, and
it also goes the other way: a save played here, back onto the PS5. Neo's
importer does neither of those; it adds to what you have.

## What is done differently from ScarlettPort

The importer Neo's is ported from writes the new slot's name and number
into the save file when the save goes into another slot than it came from.
Tried here, that makes the game **list the save and then answer "Couldn't
load"**:

| the file in manual slot 1 | listed | loads |
|---|---|---|
| untouched (still calls itself `SARC0015`, slot 15) | yes | **yes** |
| only the slot's name rewritten | yes | no: "Couldn't load" |
| only the slot's number rewritten | yes | no: "Couldn't load" |
| both rewritten (as that importer does) | yes | no: "Couldn't load" |

The reason: the file's header has a check value of its own, and the file
ends in a keyed code over header and data; a rewritten header fits neither.
So Neo leaves the file byte for byte and builds only the wrapping.

## If it does not work

| What you see | What it means |
|---|---|
| "no readable PS5 save was found there" | An encrypted export (`PPSA38500_saves.zip`), an `sdimg_` image or another file. Use the **decrypted** export. |
| "damaged or was edited" | The file's own check value does not fit. Export it again and change nothing. |
| "the game's settings or profile file" | Give the zip, or a file named `SARC` and four digits. |
| "incomplete" | It was copied while the game was writing it. Get it again. |
| "no saves yet" | Start the game here once and let it reach the first autosave. |
| "all fifteen manual slots are taken" | There are fewer free slots than saves. Delete some in the game's Load menu. |
| Listed, but "Couldn't load" | See "What was tested" above, and please report it. |

## The format, and who worked it out

The save file starts with `ASAV` and a header of 0x170 bytes: the platform
at 4 (1 PS5, 2 Xbox), the kind at 8 (1 for a save slot), flags at 0x10, the
packed and unpacked sizes at 0x18, the time at 0x20, the save's name at 0x28
(UTF-16), the slot's name at 0x128 and number at 0x15c, the header's own
check value at 0x160, the file's length at 0x168. The check value is a
Jenkins one-at-a-time hash over the header with those four bytes zero, the
bytes taken as signed, seeded with 0x4BF672ED. The data after the header is
encrypted, the same way on both consoles, and the last 32 bytes are a keyed
code over all before them.

The Xbox version keeps the file in a container (`SARC0003~<FNV-1a of the
name>`) of two blobs: `Save Game Data`, the file, and `Save Game Header`,
296 bytes: 6, the file's length, a hash of the file at 8, the header's own
check value at 12, then the time, a field from the file's 0x154, the two
sizes and the name. Both of those are the same hash, unseeded; the header's
own is chained over its time, name, three 4-byte fields and the first hash.

- [alfizari](https://github.com/alfizari/GTA-6-Save-decrypt) worked out the
  save file: its encryption, its closing code and its header's check value.
- [earthonion](https://github.com/earthonion) wrote Garlic Save Manager,
  garlicsaves.com and GarlicTransfer.
- [LilBigJP](https://github.com/LilBigJP/ztrx-ps5-save-import) wrote the
  first PS5-to-Xbox importer and documented the Xbox slot's two files.
- [ScarlettPort](https://github.com/ZigZagBoi1/ScarlettPort)
  (GPL-3.0-or-later) wrote the importer this one is ported from
  (`launcher/src/ps5save.rs`) and the FTP route.
- [Noamb15](https://github.com/Noamb15/gta6-ps5-to-victory) wrote the
  converter above, from whose source the layout of a save tool's zip and the
  check value's seed are taken.

Neo's code is `crates/victory-gpu/src/ps5save.rs`. It holds no key of the
title's.
