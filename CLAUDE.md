# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo run                     # play the game
cargo run --features editor   # run the game inside the engine's scene editor
cargo build                   # compile check
cargo test                    # run the headless suite (see "Where the tests live" below)
cargo test <test_name>        # run a single test
cargo clippy                  # must stay clean
```

The game depends on the `insiculous_2d` engine by relative path (`../../insiculous_2d`); both checkouts must sit side by side or nothing builds. Engine crates used: `engine_core` (always) and `editor_integration` (only behind the `editor` feature). The `deion_assets` symlink at the repo root points to the shared art repo (`../deion_assets`) — read-only reference, never write through it.

## Local players

`grips.rs` lists the tongs' looks. The preview turns them left. `wardrobe.rs` changes each detached tong's texture. Keep its clip,
jaw collider, ball and current serve in place. `player_labels.rs` uses the
space above and below the court for the matching identities.

The engine's creator (`players_menu::Wardrobe`, `with_codes`) asks for letters, a color, a look
and gear before a profile's first match: `start_when_players_are_ready` stands between the menu and
the match, and `update.begin` starts it once everybody is ready. Pause changes the looks of local
players in the current mode, and a new code waits for the next match (`begin_match`). The engine
filters out remote seats. Run the wardrobe update before handling game input and keep the pause
clock stopped while editing. Call a player by `ctx.identities.label` and `.color`, never by a seat
number. `Wardrobe::label` is the longer name beside it, hidden while a Party Room shares the
screen. The editor uses a temporary roster. On the site players live on the site's profile, and
those saved before that in `beinsiculous.games.food-pyramid.players` are only read. A native build keeps
`food-pyramid.players.json`. `list_wardrobe` lists the same looks for the site's player page. Scores and
achievements stay in the existing device slots.

## Architecture

This is a single-crate game (`insiculous_breakout`) built on the in-house `insiculous_2d` ECS engine. `BreakoutGame` (in `src/types.rs`) implements the engine's `Game` trait in `src/main.rs` — `init()` loads the sheets and builds the persistent scaffolding (the counter, the solo playfield), `update()` runs once per frame. With `--features editor` the identical game runs inside the engine's scene editor via `editor_integration::run_game_with_editor`, and at `/playground/food-pyramid/` in the browser (the same feature, built by the engine's `build_wasm.sh --kind editor` and served from the site); no game code changes between the modes.

**State machine drives everything.** `GameState` (types.rs) is matched at the top of `update()` in main.rs: the menu states (`TitleScreen`, `LevelSelect`, `Achievements`) dispatch to handlers in `menu.rs`; everything else (`Serving`, `Playing`, `GameOver`) falls through to `update_gameplay()` in `gameplay/mod.rs`, which orchestrates the per-frame steps implemented across `gameplay/{paddles,balls,bricks,flow}.rs`. Flow is Title → Level Select (picking a level also picks its chaos mode) → Serving ↔ Playing → GameOver. `update_entity_visibility()` (flow.rs) hides all gameplay sprites while a menu state is active — entities persist, only `Sprite.visible` flips; the counter stays up, as Tong's court does.

**Module layout:**

- `main.rs` — `Game` impl, `GameConfig` (800×600, 60 FPS, asset/save paths anchored via `game_root!()`), editor wiring
- `constants.rs` — the sheets block (one `SheetSpec` per sheet), the `FOODS` table (`Food`, its sheet, its burst colour, its depth) and `food_for_row`, and ALL gameplay tuning (sizes derived from the measured art, speeds, brick grid, pickup timing, burst colours, the draw depths). Values tuned in the editor inspector must be copied back here to persist
- `types.rs` — `BreakoutGame` state, `Sheets`, `GameState`, `GameMode` (SinglePlayer / TwoPlayerCoop), `PaddleSide`, `Facing` and `tong_state`, `Jaw` and each tong's `TongControl`, the clip names (the contract with the sidecars), `BrickState`, `PickupKind`
- `jaw.rs` — Tong's measured jaw (the shared block, byte-identical with `games/pong/src/jaw.rs`) and the quarter turn that makes it a paddle body's collider, field-side arm only
- `spawning.rs` — the clip machines (the tong's ten states, ball, candy, one-shot), paddle bodies (kinematic, born wearing the closed capsule) and the tongs drawn on them, walls and their edge strips, loss sensors, the counter, ball (dynamic, CCD, restitution 1.0), one-shot effects, generated fallback brick grids, `rebuild_playfield()`
- `levels.rs` — six-tier pyramid rosters (`LEVELS` / `LEVELS_2P`), scene loading and legacy brick conversion
- `progress.rs` — pyramid gate rules (L1+L2 → L3 → L4/L5 → L6 via either L4 or L5) and versioned save/merge persistence (`saves/food-pyramid_progress.json` natively, `beinsiculous.games.food-pyramid.progress` on the web, in-memory in editor/tests)
- `pyramid_select.rs` — the 1992-USDA-style four-row pyramid level select (layout, 2D navigation, hit-testing, rendering, screen-reader selection)
- `cameo.rs` — Dr. Maxwell's synced `taunt`→`idle` victory cameo, tier taunt lines, and unlock banners (reusing the single `clear` music trigger)
- `gameplay/` — `mod.rs` (frame orchestration + pause gate + the F1 collider overlay), `paddles.rs` (input, the jaw's asks and machine, the body dressed in the drawn pose, offset-based bounce aim and the chomp, the tongs' placement and facing), `balls.rs` (serve glue, launch, velocity maintenance, loss, the splash and the scowl), `bricks.rs` (hit resolution + `brick_bounce_velocity`, the foil tearing), `flow.rs` (state transitions, win detection, visibility, the one-shots' drain)
- `power_ups.rs` — what candies DO (multiball / wrecking / insiculous), the collect one-shot, the wrecking sheet swap; tracking mechanics come from the engine's `Pickups<K>` / `EffectTimer`
- `menu.rs` — menu input handlers + `start_game()` (the match-start reset, which also re-aims the song)
- `music.rs` — Twin Suns: the seven bindings, the moments that trigger them, and the game's counts, over the engine's `GameMusic` (§ Music below)
- `drawing.rs` — all UI (MenuPanel menus, HUD, game-over panel, pause overlay)
- `effects.rs` — particle burst configs; `chaos_theme.rs` — the Normal-mode palette over the engine's `ChaosTheme` (the menu panels' background and border)
- `scripts/regenerate_levels.py` — the stock scene normalizer. `--check` verifies the shared prefab format
- `achievements.rs` — definitions, registration (through `register_achievements()`, which the engine calls before the window opens; `cargo run -- --achievements-manifest <path>` exports the list), win-unlock logic

**The game steps physics itself.** `BreakoutGame` owns a `PhysicsSystem` (`PhysicsConfig::top_down()`, no gravity) and calls `self.physics.update(&mut ctx.world, ctx.delta_time)` inside `update_gameplay()`. Collision events are drained ONCE per frame via `take_collision_events()` into an owned `Vec<CollisionData>`, and every consumer (paddle hits, brick hits, pickup catches, missed pickups, ball loss) reads that shared slice — a second take in the same frame would return empty. The pause gate sits above the physics step: while `PauseMenu` is active the frame ends early (no physics, no input; `ctx.time_scale` freezes the engine's particles, and only the F1 overlay is still drawn by the game).

**THE footgun — destroy-on-contact cancels rapier's impulse.** Bricks are static bodies destroyed the frame a ball contact starts. Destroying the body cancels rapier's contact impulse, so on corner hits or in the gap between two bricks (horizontal contact normal) nothing pushes the ball back — it would plough straight through the grid. The fix is `brick_bounce_velocity()` in `gameplay/bricks.rs`: the game supplies the reflection itself, pushing the ball's velocity away from the destroyed brick on the dominant contact axis (normalized by brick half-extents; ties go vertical). It is direction-agnostic (handles balls arriving downward off the top paddle) and idempotent (if rapier already reflected, it changes nothing). Armored bricks that merely take damage SURVIVE the contact, so rapier's natural reflection lands and no correction is applied. Regression tests for this live in `gameplay_tests.rs` and in the engine at `crates/physics/tests/ball_brick_bounce.rs`.

**Level scene system.** Brick layouts are authored as engine scene RON files in `assets/scenes/` — `level{1..6}.scene.ron` (solo) and `level{1..6}_2p.scene.ron` (co-op middle-band layouts), one single-food tier per pyramid level (Fruits/Watermelon, Veggies/Broccoli, Bread & Grains/Baguette, Dairy/CheeseWheel, Meats/Steak, Sweets & Fats/Donut), rostered in `levels.rs` (`LEVELS` / `LEVELS_2P` consts; chaos mode is a property of the tier). On every `start_game()` the selected scene is loaded fresh via `SceneLoader::load_from_file` (raw filesystem path — it does NOT go through `asset_base_path`, so `level_scene_path()` anchors it explicitly) and instantiated; missing/broken/empty scenes warn and fall back to the generated grid in `spawning.rs`, so the worst case is the classic layout, never a brickless game. Conventions inside the scenes:

- A brick has `Dynamic(type: "BrickState", data: {"value": 40, "hits_left": 2, "drop": "wrecking"})` and a transform and static, colliding body. Use 1–9 hits and omit `drop` for a plain payout. The available candies are `multiball`, `wrecking` and `insiculous`. Entity names and positions can change independently of these values.
- Open or save these scenes with Breakout's own editor (`cargo run --features editor`). Its Inspector displays the game component, and RON or the editor command API can edit the fields. A level loaded for editing stays in the Play snapshot. The match reloads the selected level and suppresses the open scene's authored brick colliders and sprites until the editor restores the snapshot.
- The food comes from the `SpriteAnimation` sheet and supplies the burst colour. Choose the armored prefab when authoring multiple hits with stock food art. Its scene starts the `armored` clip. The editor save pipeline flattens prefabs while preserving the component.
- The match loader reads old name/tag-only levels for compatibility. A typed scene with leftover legacy brick colliders falls back to the generated grid, as does any failed or empty load.


**Co-op (2P) restructures the playfield.** `rebuild_playfield()` (spawning.rs) tears down and respawns walls/sensors/paddles every match start: solo keeps the classic solid top wall; co-op REMOVES it (destroying the collider matters — a hidden static wall would still block) and adds a top loss sensor plus P2's paddle at `PADDLE_TOP_Y`. Score and lives are shared; the serve goes to whichever side lost the last ball (`serve_side_after_loss`). Paddle bounces are side-aware (`paddle_bounce_direction_for` — a paddle always returns the ball toward the field). Input: P1 = bottom paddle + mouse, P2 = top; solo's lone paddle listens to BOTH player slots so WASD, arrows, and either pad all work.

**Coordinate and scale conventions (the main trap):**
- World origin is screen center; window is 800×600 (`WIN_W`/`WIN_H`).
- The renderer multiplies `Transform2D.scale` by `RENDER_UNIT = 80.0` to get pixel size — that's why sprite scales are `size / 80.0` (`SheetSpec::scale()`, and the `(0.8, 0.4)` brick scales in the scene files).
- Collider shapes use **absolute pixels** and IGNORE `Transform2D.scale` entirely. Sprites and colliders are sized through different paths, so they can silently diverge — the scene files keep `scale (0.8, 0.4) ↔ half_extents (32.0, 16.0)` in sync, and the generator writes both. `F1` in-game (or `C` in the editor) overlays collider outlines to check; `levels_tests.rs` asserts every shipped level's colliders match the brick dimensions.

**Chaos modes** are bound to pyramid tiers: L1 Fruits & L2 Veggies = Normal, L3 Bread & Grains = Insane (global `speed_mult` grows `INSANE_SPEED_GAIN` per paddle hit), L4 Dairy & L5 Meats = Ridiculous (two-ball serves), L6 Sweets & Fats = Insiculous (both). `ctx.chaos_mode` is mirrored from the tier pick so engine readers agree. `chaos_theme.rs` overrides only the Normal palette. The tier pick is the only thing that changes the mode.

**Power-ups**: the insiculous trio — Multiball (+1 ball, cap `MAX_EXTRA_BALLS`), Wrecking (10s one-hit-kill, refresh-not-stack, Deion frozen), Insiculous (both). Dropped by bricks with a candy in `BrickState` as falling candies — sensors the size of the candy's drawn body — caught with either tong; a catch unwraps where the candy was. Drop-bricks pulse their emissive channel (`pulse_drop_bricks`); armor damage plays the foil frames — the two never fight.

**Where the tests live** (all headless, `cargo test`):
- `src/flow_tests.rs` — the match through the engine's `GameHarness` over the synced art: the tong on its unturned paddle and its facing, a fresh serve drawn on the serving paddle, the scowl only for the last ball, the splash from the sheet the ball wore, restart and quit leaving nothing, the wrecking sheet swap, the collect where the candy was (two kinds in one frame included), every level's bricks on the loaded sheets, drawn at their cell over a collider of the same size (the prefab's scale, which no override restates)
- `src/gameplay_tests.rs` — bounce math, `brick_bounce_velocity` corner/gap cases, armored-brick physics integration, candy catch and miss, min-vertical enforcement, serve sides, refresh-rate-independent paddle travel and external-move reconciliation
- `src/levels_tests.rs` — every shipped scene parses, bricks valid, fits the playfield, every collider is the cell, row N is row N's food, each scene's brick count, armor and drops, armor autoplays foil, one depth per food sheet
- `src/jaw_tests.rs` — the jaw through the harness: the body wears the drawn frame through a whole bite and opening, a press's own frame is no chomp, a chomp's aim and speed and what ends it, a pull-back made mid-bite, a held ball counts one hit, no hit while serving, a beaten ball falls through the trailing arm, the scowl on a shut body, the launch's wind-up (both serve sides, Ridiculous's second ball — from a paddle the mouse just moved, mid-scowl) and the held bite after it, Player 2's chomp, the keys, P2's field, the right button, the multiball ball spawned clear, Deion's circle and splash
- `src/jaw.rs` — every tong clip's pose table against the synced sidecars, the closed pose is `capsule_x(78, 11)`, each split pose is Tong's field-side arm and pad turned point by point, nothing trails, the facing's lean, the open reach and the mouth under Deion
- `src/constants.rs` — every sheet read back against its synced sidecar (grids, clip names, one-shots play once), the specs and the derived numbers, Deion at the meatball's size, the channel over the wall, the chomp's spray unlike the grips, the depth ladder
- `src/spawning.rs` — grid geometry, payouts, co-op playfield swap, no tong or strip outliving a rebuild, the counter
- `src/music_tests.rs` and `src/music_movement_tests.rs` — the song through the harness on its virtual clock: the sidecar's seven bindings and modes, the bass line tiling the loop, the song after `init`, each moment's trigger and source (a destroyed brick on the game's, a foil brick's and a paddle's on their own, ended with them), the frame's order (paddle before brick, bricks in reverse spawn order, the last brick before the clear), the stinger's notes held and released, the pause jam, a match start's identity rule, a missing bank
- `src/title_screen_tests.rs` — the synced title art and the menu fit the window with the menu under the art's content; the art draws on the title screen only, and again on returning to it
- `src/achievements.rs`, `src/power_ups.rs`, `src/gameplay/paddles.rs` (the machine moves only from rest, a facing waits out a scowl, the dead zone and the field side)

`src/test_support.rs` holds the shared fixtures: the sheets read back through the engine's GPU-free load path, the whole game driven through the engine's `GameHarness`, and the ball moves the jaw, flow and music tests share (`launch`, `place_ball`, `send_past_the_bottom`). The jaw-specific fixtures live in `src/jaw_tests/support.rs`.

**Paths:** assets and saves resolve through `engine_core::game_root!()` (exe directory if it contains `assets/`, else `CARGO_MANIFEST_DIR`), so `cargo run` works from any cwd. Achievements persist to `saves/breakout_achievements.json`, input bindings to `saves/input_settings.json`.

**Editor naming:** spawned entities that appear in the hierarchy get `Name` components — "Paddle P1" (the body) and "Tong P1" (its art), "Deion", "Deion (extra)", "Candy (Wrecking Ball)", "Splash", "Court", "Wall left 0"; the stock fixture's `brick_r{row}_c{col}` labels identify grid cells in its layout tests.

## The Food Pyramid (landed 2026-09-25)

Breakout is the **third of the six Phase G Deion re-skins**, after Tong and Chicken Coop. In the
re-skinned build the paddle is **Tong's tong** lying on the counter, and it bites; the ball is **Deion**
as a water ball the meatball's size, the wall is **six tiers of food** — donut, steak, cheese wheel, baguette, broccoli,
watermelon from the top row down, the pyramid from its peak to its base — armored bricks are
**foil-wrapped**, and the power-ups are **wrapped candies**. The game is played on Tong's kitchen
counter. In-game it is **THE FOOD PYRAMID** (the title menu and the window title). The crate is still
`insiculous_breakout`, `BreakoutGame` is still the game type, and the ten achievement ids are
unchanged. The site names it **The Food Pyramid** at `/games/food-pyramid/`, the former
`/games/breakout/` redirecting there, and its web save keys are `beinsiculous.games.food-pyramid.*`,
with the former `beinsiculous.games.breakout.*` keys read at boot.

- **Art enters only through the sync.** `assets/sprites/sync.list` pins the `deion_assets` commit
  for the bricks, candy, balls, grips, court and branding.
  `python3 deion_assets/scripts/sync_sprites.py .` copies each PNG and
  its `.sheet.ron` sidecar in, and `--check` hashes the copies against the pinned blobs. Never
  hand-copy or hand-edit a file there — fix the master in `deion_assets` and re-sync. The working
  set's `scripts/check-sprite-sync.sh` runs that check over every game.
- **The sheets block** in `src/constants.rs` defines each reference sheet as the engine's `SheetSpec`: its
  path, its cell, and the opaque box of the reference frame, **measured** from the synced PNG
  (bottom-right one past the last opaque pixel). The tongs, the court and the edge are the bytes
  Tong measured.

  | subject | cell | box | what it drives |
  |---|---|---|---|
  | six food bricks | 64×32 | **the whole cell** (stated) | collider, sprite, pitch 68 × 36 |
  | tong, closed | 64×96 | 22×78 at (21, 9), centred | the paddle capsule `capsule_x(78, 11)` |
  | Deion, water and frozen | 32×48 | the 30 px body (1, 18)–(31, 48), mohawk excluded, equal on both | the ball's radius-15 circle and anchor |
  | multiball / wrecking / insiculous candy | 48×48 | 39×21 / 39×29 / 39×27 (`idle` union) | each candy's sensor |
  | court tile / court edge | 64×64 / 64×16 | the whole cell | the counter, and the 16 px walls |

- **Every brick's collider is its cell, not its food** — the stated exception to "the drawn thing
  covers the real thing": the smaller foods sit inside their cells with margins (the cheese wheel
  7 px a side, the baguette 7 px above and 6 below), and a ball bounces off that margin. Each food's
  own box would open gaps between the foods. The polish batch may draw the foods closer to their
  cells' edges; no code changes when it does.
- **Deion is the meatball's size** (Jesse's play test, 2026-09-25): at 16 px he was hard to see. His
  30 px body is wider than the open tong's 28 px mouth, so a bite deflects him and never swallows
  him; his crest is drawn, not collided, and draws over whatever he touches. The wall starts 18 px
  lower (`BRICK_TOP_Y` 222), leaving a 46 px channel under the ceiling to match the flanks, so he
  can ride a flank up and over the top.
- **The tong is art beside its body.** The paddle is a kinematic body that never turns — physics
  turns a collider with its body, and the F1 overlay draws outlines unrotated — and the tong is a
  sprite-only entity turned a quarter (`TONG_ROTATION`), placed on its paddle after every physics
  step and spawned and drained with it in `rebuild_playfield`. The mouth points the way the paddle
  last moved (`_up` left, `_down` right); a jaw or facing change lands only at rest.
- **The jaw is Tong's, turned a quarter.** Pushing toward the field bites (P1: W, ↑ or the stick up;
  P2 in co-op: down), pulling away opens, a stick inside the 0.5 dead zone holds; solo merges both
  slots' axes. Player 1's right mouse button bites on its press and opens on its release; it is fixed, as mouse
  steering is, and the Settings menu refuses it as a binding (`with_fixed_control`). Every
  device asks only on its edge, so whichever asked last wins, and within a frame the button outranks
  the axis. The machine is Tong's ten states, one fixed table, `scored_on` always landing `closed`.
- **The body wears the frame the tong drew** (`jaw.rs`): Tong's measured pose collider turned onto
  the counter, dressed before the physics step from the animation's clip and clip-relative frame —
  one frame behind, since the engine advances animations after `update`. **Only the field-side arm
  and pad collide**, in every split pose: the trailing ones are art, because a ball that has beaten
  the paddle must not bounce back off the jaw's back. A contact counts only from the field side,
  and only in play.
- **The serve holds the jaw shut.** While serving the body wears the closed capsule whatever the
  tong draws, so the scowl's arms rising into the resting ball are art. The launch opens every jaw
  through `opening` — never a jump to `open`, whose field-side arm would overlap the rising ball —
  and no ask is read until it lands; a bite held through the launch lands right after. A ball spawned
  in play (multiball) appears above the open pad's reach (`EXTRA_BALL_OFFSET_Y`).
- **The chomp shot.** A contact while the tong is drawing a `closing` frame — the same frame the
  collider wore, never the machine's state — narrows the aim to ±30° and holds that ball at
  ×1.15 speed until its next plain paddle hit, its loss, or the match's end. It sprays the pale rim of
  Deion's water, unlike either grip or a lost ball's splash.
- **One depth per sheet, never per entity.** The batcher draws a texture's batch whole, ordered by
  its lowest depth, and the sprite pipeline writes depth for transparent texels too — so a sheet with
  entities under and over another sheet's depth would punch holes in it. The ladder in
  `constants.rs` nests the counter, the strips, the six food sheets, the tongs, the two ball sheets
  (a splash at its ball's) and the three candy sheets (a collect at its candy's); a renderer that
  discards transparent texels is `insiculous_2d#154`.
- **1×, pixel-snapped** (`GameConfig::with_pixel_snap(true)`): one art pixel per window pixel at
  `RENDER_UNIT = 80`, nearest filtering, no faked scale. Every art sprite is drawn white with
  emissive 0; the chaos themes colour only the particles and the menus.
- **Stock wall formatting.** `scripts/regenerate_levels.py` preserves authored positions and
  brick data while sharing each food prefab and its armored twin. The layout and collider tests
  hold the stock scenes to `constants.rs`.
- **The pyramid roster** (landed 2026-12-25) — six single-food tiers climbed from the base (`Fruits` + `Veggies` → `Bread & Grains` → `Dairy` + `Meats` → `Sweets & Fats` via either Dairy or Meats), its four-row pyramid level-select screen, versioned unlock save (`beinsiculous.games.food-pyramid.progress`), tier-flavored candy callouts, and Dr. Maxwell's taunt cameo on clear (reusing the single `clear` music trigger).
- **Style SSOT:** `deion_assets/DEION_STYLE.md` via the `deion_assets -> ../../deion_assets`
  symlink. AI art is quarantined (`ai_` prefix, `deion_assets/ai/` only). See §6 of
  `deion_assets/DEION_STYLE.md` for the policy on free and paid releases.
  **The Food Pyramid is limited to free releases until Jesse's cleanup pass**.
  The synced copies keep their `ai_` prefix.
  `deion_assets/scripts/check_no_ai_assets.sh assets` fails on a paid release that contains them.
  The exit is a hand-cleaned master outside `deion_assets/ai/`, re-exported without
  the prefix, with the `sync.list` line moved to it.
- Sheet clip names (`.sheet.ron` sidecars) are the stable API between art and code; `types.rs`
  spells each one once.

## Music (Twin Suns, 2026-12)

The Food Pyramid plays the 32-bar loopable arcade arrangement of **Twin Suns**:
120 BPM, 4/4, E minor (`64.0`-second loop ending cleanly at tick `61440`). Its phrases, drum
rows and sounds are the full song's, fitted to it by measurement: modal `Intro Bell`,
`Slow Bass`, `GlockenBlocks` and `Shimmer Arp`, a `Drop Bass` with `Max Nasty` two octaves
above it, and the song's own drum kit. The backing patches, `twin_suns_drums.evilkit` and
`inserts.json` are authored files that `compose.py` only references. `src/music.rs`
routes game events over engine `GameMusic`; existing lifecycle/order tests live in
`src/music_tests.rs`, with movement and harmony tests in `src/music_movement_tests.rs`.

- The score is `assets/ai/music/ai_food_pyramid.mid`; its sidecar is saved exclusively
  through `SongDocument`. MIDI Evil sources, original patches, recipes and deterministic
  regeneration are in `music-source/`. Backing uses E minor / C major natural
  `[0, 2, 4, 7, 9, 11]`; all six cue tracks use `{D, E, G, A}` (`[2, 4, 7, 9]`) with
  no semitone or tritone clashes. Background tracks are separate from cues.
- Backing plays from init through menus, pause and game over. Game pause never pauses
  the conductor. All parts are unquantized for immediate feedback.

  | binding | moment | part/mode | sound (legacy instrument ID) | source |
  | --- | --- | --- | --- | --- |
  | brick | destroyed brick | march / Loop | brittle glass (trumpet) | game, outlives brick |
  | armor | surviving foil hit | march / Loop | heavier crunch (trombone) | brick, ends on destruction |
  | paddle | tong bounce/chomp | bass / AtSongPosition | solid bounce (tuba) | paddle |
  | loss | each lost ball | loss / Loop | low falling chord (timpani) | game |
  | clear | board cleared | clear / Loop | bright held reward (trumpet) | game |
  | menu | pause navigation | jam / Loop | glass counter-line (trumpet) | menu |
  | move | tong onset/reversal | movement / Loop | quiet slide (movement) | paddle |

- Brick/armor share their hook cursor; movement has an independent part. The positional
  bass consists of contiguous 240-tick notes through all 32 bars, so paddle hits cannot
  land in rests. The clear chord holds for 480 ticks and releases normally.
- Movement requires actual post-physics horizontal travel and a gesture speed above
  15 px/s. Keyboard/stick begin with clamped commanded speed; mouse begins with input delta
  per frame. Both are averaged over the capped idle gap on a resumed gesture. Pointer gaps up to 33 ms remain one gesture; idle beyond that
  resets its direction history. The speed window is capped at 33 ms, so more
  widely separated pointer events count as separate gestures. Physics-free frames preserve held movement history. A 180 ms
  cooldown limits travel onsets/reversals; a suppressed actual reversal is consumed rather than delayed (input changes alone do not count). Both players work, including P1's mouse. Steady motion, stationary or
  clamped paddles, pause and menus stay quiet. Restart/title/pause reset detectors.
  A single opposite input sample with actual travel can count as a reversal; the
  cooldown bounds this quiet feedback. A one-sample nudge can remain silent if its
  travel and request do not coincide, or idle averaging leaves it below threshold.
  Absolute mouse takeover opposite the current gesture direction is not a new
  movement onset; continued same-direction dragging remains that gesture until
  an idle gap resets its history. The installer targets the stock movement part;
  deliberate custom part mappings are maintained in the Conductor panel.
- Movement is observed before the existing contact passes; their order stays paddle,
  bricks in reverse spawn order, lost balls, clear. Rebuilding the playfield ends old
  paddle sources; surviving foil notes likewise end when their brick disappears.
- Match restart requests a missing song, seeks this game's song to its top, and leaves
  an editor-selected different song alone. Pause navigation jams once per navigation
  input, never on open or from pointer selection. Missing-bank failures remain logged and counted.
- Telemetry includes bricks, armor_hits, paddle_hits, losses, clears, moves, jam_units
  and refused (`?telemetry=1` / `FOOD_PYRAMID_TELEMETRY=1`).
- `assets/soundfonts/ai_food_pyramid.sf2` contains only original finite MIDI Evil
  samples. Five triggered slots, one layer per key, below 4 MiB. The prepare script
  stages the shared engine build pipeline; it has no downloaded bank fallback.
- **Settings:** the engine's shared `SettingsMenu` opens from the title row and from the pause
  menu, both built from `settings_descriptor()` in `menu.rs`, which names what each
  `GameAction` does here. `main.rs` and the non-editor half of `web_entry.rs` name the studio
  slot and the `food-pyramid` game slot. The title's Settings row answers to this machine's
  devices only (`MenuInput::read_local_title_confirm`), never to a Party Room guest. `settings_tests.rs`
  holds it.
- `dev` of the site serves `/games/food-pyramid/v16/`, from before the six tiers; the next game build is v17. Its page still describes v16, and the profile backup does not carry the `progress` save yet: both come with that build. The local editor
  uses `/playground/breakout/v10/` for its changed asset set. Studio keeps
  the published v9 editor and its original assets together until a separate
  editor rollout. Keep the previous playable version for rollback. The checks in
  `src/web_entry.rs` must agree for every later release.
- Dr. Maxwell's future clear cameo remains `breakout#3`'s and uses `clear`.

## Work tracking

Open work lives on the **Studio Board** (https://github.com/orgs/beinsiculous/projects/1)
as issues in this repo. **Always pass `-R beinsiculous/breakout`** — a bare `gh` command
resolves against the session's working directory, which is often the working-set root, so
it lists and files against the wrong repository.

```sh
gh issue list -R beinsiculous/breakout
gh api repos/beinsiculous/breakout/milestones --jq '.[] | "\(.title): \(.description)"'
```

Issues are grouped into **sprint milestones**; each description records the batch's
internal order and its gates. Take the next unblocked issue in a sprint, not an arbitrary
one. Claim by assigning yourself; close with `fixes beinsiculous/breakout#N` in the commit.

**Unfinished work becomes an issue.** Anything you don't finish — work you deferred, debt
you created, a follow-up you spotted — is filed before you report done. Never buried in a
doc, never left as a bare `TODO:`, never dropped. The `file-issue` skill carries the shape;
`sprint-planning` groups issues into shippable batches.

## Review workflow

- The adversarial-review skill lives in `.claude/skills/adversarial-review/`; prompt templates in `prompts/`.
- Approved plans go to `review/<subject>/plan.md` — `review/` is shared by every session at once, so claim your own `review/<subject>` with a plain `mkdir review/<subject>` (no `-p`: an existing directory belongs to another session and is never touched) — and are reviewed via `scripts/request-review.sh plan review/<subject>/plan.md --reviewer=kimi` BEFORE implementation (a PostToolUse hook on ExitPlanMode reminds about this).
- Commits over 100 changed lines are gated by `scripts/commit-review-hook.sh` (PreToolUse hook on Bash); `ADV_REVIEWED=1` asserts a code-mode review actually happened and is not a skip. Skipping is the developer's call, made in the last lines of the commit message (`Adversarial-Review-Skipped: <reason over 10 characters>` and `Skip-Signed-Off-By: <name>`); an agent never writes those trailers — it asks instead.
- `review/` is gitignored transients (keep `review/.gitkeep`).
- NOTE: `scripts/request-review.sh` and `scripts/commit-review-hook.sh` are copies — the canonical ones live in the working-set root, not in `insiculous_2d`. Never edit a copy: fix the root's and re-copy, and `scripts/check-skill-parity.sh` there reports any repo that drifted.
