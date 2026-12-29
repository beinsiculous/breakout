# Twin Suns (The Food Pyramid Arcade Arrangement)

32-bar loopable E-minor atmospheric electro-breakbeat arrangement of **Twin Suns** for
The Food Pyramid, CC0-1.0. Every sound is original MIDI Evil synthesis, its settings
fitted by measurement to the full song; the bank holds no third-party samples or
recordings.

## Structure & Harmony

- **120 BPM**, explicit **4/4**, **480 PPQ**, **32 bars** (`61440` ticks = `64.0` seconds exact).
- **Bars 1–4 (`Intro`):** `Intro Bell` (`E4→E5 | C5→B4→A4→B4`) + `Slow Bass` + the slow beat.
- **Bars 5–8 (`Build`):** the same with `GlockenBlocks` (`C6→B5→A5 | C6→B5→E6`).
- **Bars 9–16 (`Drop 1`):** breakbeat, `Drop Bass` and, two octaves above it, `Max Nasty`;
  `Shimmer Arp` enters in bars 13–16.
- **Bars 17–24 (`Break`):** `Intro Bell`, `GlockenBlocks` and `Slow Bass`; the drums rest in
  bars 17–20 and return in bars 21–24.
- **Bars 25–32 (`Drop 2`):** breakbeat, `Drop Bass`, `Max Nasty` and `Shimmer Arp`, ending
  cleanly at tick `61440`.

The phrases, the sixteenth-step drum rows and the order of the sections are the full song's;
only the section lengths are cut to the 32-bar loop.

Backing pitched material uses E minor / C major natural `[0, 2, 4, 7, 9, 11]`. All six
cue tracks (`melody`, `bass`, `dirge`, `stinger`, `jam`, `movement`) stay in
`{D, E, G, A}` (`[2, 4, 7, 9]`), excluding semitones (`1, 11`) and tritones (`6`)
against every backing pitch class. `foil_crunch` and `fallen_shelf` use octave (`1200c`)
rather than fifth (`700c`) secondary detunes to stay aligned with the C-major/E-minor
field. Background track names never select any cue part.

## Sources & Bank

The six backing patches under `patches/`, `twin_suns_drums.evilkit` and `inserts.json` (each
backing instrument's equalizer) are authored files; edit them directly. `compose.py` holds
the notes and the five cue patches. **Running `compose.py` replaces `twin_suns.evil`, the
cue patches, `bank.json` and `render.json`.**

- The bell, arp, slow bass and glocken are modal: a handful of decaying partials each. The
  bank keeps the rings by rendering them inside the note and releasing slowly.
- The arp stops at its fifth partial, because its highest note's seventh would pass the
  16 kHz Nyquist limit and fold back.
- The kit's samples are renders of layered MIDI Evil drum synthesis with the song's levels
  and equalizer applied. A hit holds until its budget ends or its pad strikes again.
- Levels live in the patches and pads, never in instrument gain: the MIDI export also sends
  that gain as CC 7, so it would count twice.

All seven bindings, five SoundFont preset slots (`56` `brick_glass`, `57` `foil_crunch`,
`58` `tong_bounce`, `47` `fallen_shelf`, `59` `tong_slide`), and source ownership/order
are unchanged. `bass` (`AtSongPosition`) tiles ticks `0..61440` with contiguous 240-tick
notes; `clear` holds 480 ticks on `stinger`; all parts are `quantize: Off`.

Render recipe: seed `7200` plus instrument index, `32000` Hz, velocity `127`, master
gain `0.8`, exact per-key zone sizing (`60` WAV zones).
Final bank size: **`3,971,626`** bytes (`ai_food_pyramid.sf2`, `< 4 MiB`),
**`9,409`** bytes (`ai_food_pyramid.mid`). Peak backing polyphony: **`7`** voices (`<= 8`).

## Rebuild and install

From `games/breakout` in the normal working-set sibling layout:

```sh
python3 music-source/compose.py
python3 music-source/build.py /tmp/breakout-build-a
python3 music-source/build.py /tmp/breakout-build-b
cmp /tmp/breakout-build-a/ai_food_pyramid.mid /tmp/breakout-build-b/ai_food_pyramid.mid
cmp /tmp/breakout-build-a/ai_food_pyramid.sf2 /tmp/breakout-build-b/ai_food_pyramid.sf2
cp /tmp/breakout-build-a/ai_food_pyramid.mid assets/ai/music/ai_food_pyramid.mid
cp /tmp/breakout-build-a/ai_food_pyramid.sf2 assets/soundfonts/ai_food_pyramid.sf2
cargo run --example install_music
```

Keep the previous `.mid.ron` when exporting; `install_music` saves bank/provenance and
fingerprint strictly through `SongDocument`.

## Auditions

```sh
python3 music-source/preview.py
```

Renders `129`-second `idle.wav`, `sparse.wav`, and `dense.wav` (two complete 64-second
loops plus one second) plus 8-second `demo-*.wav` and `isolated-*.wav` cues through the
real engine `Conductor` and limiter. All renders must report `clipped=0`,
`limited_samples=0`, zero non-finite/rejected/late/stale/silent triggers.
