# Twin Suns (The Food Pyramid Arcade Arrangement)

32-bar loopable E-minor atmospheric electro-breakbeat arrangement of **Twin Suns** for
The Food Pyramid, CC0-1.0. Synthesized exclusively with original MIDI Evil synthesis
and MIDI Evil's built-in synthesized `maxwell` drum kit; no third-party samples or
recordings.

## Structure & Harmony

- **120 BPM**, explicit **4/4**, **480 PPQ**, **32 bars** (`61440` ticks = `64.0` seconds exact).
- **Bars 1–4 (`Intro`):** `Intro Bell` (`E4→E5 | C5→B4→A4→B4`) + `Slow Bass` + halftime
  `maxwell` `Slow Drums`.
- **Bars 5–8 (`Build 1`):** `Intro Bell` + modal `GlockenBlocks` (`C6→B5→A5 | C6→B5→E6`)
  + `Slow Bass` + `Slow Drums` + bar-8 snare fill.
- **Bars 9–16 (`Drop 1A & 1B`):** syncopated breakbeat `Drop Drums` (kicks on steps
  `[0, 2, 3, 6, 8, 10, 11, 14]`), `-1189c` `Evil-303` `Drop Bass`, **+1-octave `Max Nasty`**
  lead (`E4..C5`, `MIDI 64..72`), and `Shimmer Arp` entering in bars 13–16.
- **Bars 17–24 (`Break`):** atmospheric halftime break with soft `Intro Bell`,
  `GlockenBlocks`, and `Slow Bass`; drums rest bars 17–20 and return bars 21–24 with a
  snare build.
- **Bars 25–32 (`Drop 2 Climax`):** full breakbeat + `Drop Bass` + +1-octave `Max Nasty`
  + `Intro Bell` + `Shimmer Arp`, ending cleanly at tick `61440`.

Backing pitched material uses E minor / C major natural `[0, 2, 4, 7, 9, 11]`. All six
cue tracks (`melody`, `bass`, `dirge`, `stinger`, `jam`, `movement`) stay in
`{D, E, G, A}` (`[2, 4, 7, 9]`), excluding semitones (`1, 11`) and tritones (`6`)
against every backing pitch class. `foil_crunch` and `fallen_shelf` use octave (`1200c`)
rather than fifth (`700c`) secondary detunes to stay aligned with the C-major/E-minor
field. Background track names never select any cue part.

## Sources & Bank

`twin_suns.evil` and the eleven synth patches under `patches/` (plus built-in `maxwell`
drums) are editable MIDI Evil sources. **Running `compose.py` replaces hand-edited
project and patch sources.** Do so only when intentionally regenerating from the recipe.

All seven bindings, five SoundFont preset slots (`56` `brick_glass`, `57` `foil_crunch`,
`58` `tong_bounce`, `47` `fallen_shelf`, `59` `tong_slide`), and source ownership/order
are unchanged. `bass` (`AtSongPosition`) tiles ticks `0..61440` with contiguous 240-tick
notes; `clear` holds 480 ticks on `stinger`; all parts are `quantize: Off`.

Render recipe: seed `7200` plus instrument index, `32000` Hz, velocity `127`, master
gain `0.8`, exact per-key `max_ticks` zone sizing (`58` WAV zones). `maxwell` percussion
zones match each pad's natural duration strictly below `maxwell_kit()` lengths.
Final bank size: **`3,086,520`** bytes (`ai_food_pyramid.sf2`, `< 4 MiB`),
**`8,903`** bytes (`ai_food_pyramid.mid`). Peak backing polyphony: **`7`** voices (`<= 8`).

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
