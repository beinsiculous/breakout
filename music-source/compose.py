#!/usr/bin/env python3
"""Author Twin Suns (32-bar 120 BPM E-minor atmospheric electro-breakbeat) for The Food Pyramid.

The backing sounds are authored files this script only references: six patches under patches/
(BACKING), the twin_suns_drums.evilkit drum kit and inserts.json. Regeneration replaces the
project, the five cue patches and the bank recipes under music-source/.
"""
import json
from pathlib import Path

SOURCE = Path(__file__).resolve().parent
TPQ = 480
BAR = 4 * TPQ
SIXTEENTH = 120
LOOP_END = 32 * BAR
SAMPLE_RATE = 32000

# twin_suns_drums.evilkit pads (base_note = 36)
KICK = 36
SNARE = 37
CLOSED_HAT = 38
OPEN_HAT = 39
CRASH_ONE = 40
CRASH_TWO = 41
RIDE = 42

BACKING = [
    ('intro_bell', 10),
    ('slow_bass', 38),
    ('glocken_melody', 14),
    ('shimmer_arp', 98),
    ('drop_bass', 39),
    ('max_nasty', 80),
]


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def note(key, tick, duration=120, velocity=100):
    return dict(pitch=int(key), start_tick=int(tick), duration_ticks=int(duration), velocity=int(velocity))


def osc(waveform, frequency=440.0, amplitude=1.0, detune_cents=0.0):
    return dict(
        waveform=waveform,
        start_frequency_hz=frequency,
        end_frequency_hz=frequency,
        amplitude=amplitude,
        detune_cents=detune_cents,
    )


def env(attack, decay, sustain, release=0.05):
    return dict(
        attack_seconds=attack,
        decay_seconds=decay,
        sustain_level=sustain,
        release_seconds=release,
    )


def low_pass(cutoff_hz, envelope_amount, resonance, stages=4, key_tracking_ratio=0.6):
    return dict(
        mode='low_pass',
        cutoff_hz=cutoff_hz,
        envelope_amount=envelope_amount,
        resonance=resonance,
        stages=stages,
        key_tracking=True,
        key_tracking_ratio=key_tracking_ratio,
    )


def synth_patch(name, seed, gain, envelope, duration_seconds=1.2, **extra):
    patch = dict(
        name=name,
        sample_rate=SAMPLE_RATE,
        seed=seed,
        gain=gain,
        duration_seconds=duration_seconds,
        pitch_tracking=True,
        envelope=envelope,
    )
    patch.update(extra)
    return patch


def modal(ratio, amplitude, decay_seconds, pitch_gain_per_octave):
    return dict(
        ratio=ratio,
        amplitude=amplitude,
        decay_seconds=decay_seconds,
        pitch_gain_per_octave=pitch_gain_per_octave,
    )


def main():
    patch_specs = [
        # Five legacy Food Pyramid cue patches (programs 56, 57, 58, 47, 59)
        (
            'brick_glass',
            56,
            synth_patch(
                'brick_glass',
                7206,
                0.90,
                env(0.002, 0.22, 0.22),
                oscillator_mode='ring2',
                oscillators=[
                    osc('fm_crystal', 440.0, 0.86),
                    osc('triangle', 440.0, 0.80, detune_cents=1200.0),
                ],
                filter=low_pass(3400.0, 1.4, 0.34, stages=4, key_tracking_ratio=0.6),
                aux_envelope=dict(
                    envelope=env(0.006, 0.14, 0.0),
                    pitch_depth_cents=320.0,
                ),
                waveshaper=dict(drive=1.8, contour=0.0, level=0.84),
            ),
        ),
        (
            'foil_crunch',
            57,
            synth_patch(
                'foil_crunch',
                7207,
                0.66,
                env(0.001, 0.15, 0.0),
                oscillator_mode='ring',
                # Octave detune (not fifth) keeps ring-mod carrier aligned with Twin Suns's C major / E minor field.
                oscillators=[
                    osc('square_triangle', 440.0, 0.88, detune_cents=1200.0),
                    osc('saw_odd', 440.0, 0.86),
                ],
                filter=low_pass(2200.0, 1.5, 0.38, stages=4, key_tracking_ratio=0.6),
                waveshaper=dict(drive=2.0, contour=0.0, level=0.76),
            ),
        ),
        (
            'tong_bounce',
            58,
            synth_patch(
                'tong_bounce',
                7208,
                0.56,
                env(0.001, 0.11, 0.0),
                oscillator_mode='mix',
                oscillators=[
                    osc('saw', 440.0, 0.85),
                    osc('triangle', 440.0, 0.45),
                ],
                filter=low_pass(1450.0, 1.6, 0.52, stages=4, key_tracking_ratio=0.75),
                filter_envelope=env(0.001, 0.10, 0.0),
                waveshaper=dict(drive=1.8, contour=0.0, level=0.68),
            ),
        ),
        (
            'fallen_shelf',
            47,
            synth_patch(
                'fallen_shelf',
                7209,
                0.52,
                env(0.002, 0.30, 0.10),
                oscillator_mode='mix',
                oscillators=[
                    osc('saw', 110.0, 0.72),
                    osc('square_triangle', 110.0, 0.52, detune_cents=1200.0),
                    osc('noise', 110.0, 0.36),
                ],
                filter=low_pass(520.0, 2.2, 0.50, stages=4, key_tracking_ratio=0.5),
                filter_envelope=env(0.003, 0.28, 0.12),
                aux_envelope=dict(
                    envelope=env(0.005, 0.28, 0.0),
                    pitch_depth_cents=-420.0,
                ),
                waveshaper=dict(drive=2.2, contour=0.0, level=0.74),
            ),
        ),
        (
            'tong_slide',
            59,
            synth_patch(
                'tong_slide',
                7210,
                0.45,
                env(0.001, 0.032, 0.0),
                oscillator_mode='mix',
                oscillators=[
                    osc('triangle', 440.0, 0.80),
                    osc('fm_crystal', 880.0, 0.22),
                ],
                filter=low_pass(2100.0, 0.7, 0.16, stages=2, key_tracking_ratio=0.5),
            ),
        ),
    ]

    for name, _, patch in patch_specs:
        save(SOURCE / 'patches' / f'{name}.json', patch)

    # The bells ring on past the written note, as they do in the full song.
    ring_seconds = {'intro_bell': 1.0, 'glocken_melody': 0.9, 'shimmer_arp': 0.6}
    inserts = json.loads((SOURCE / 'inserts.json').read_text())

    specifications = (
        [(name, program, True) for name, program in BACKING]
        + [('twin_suns_drums', 0, False)]
        + [(name, program, True) for name, program, _ in patch_specs]
    )
    instruments = []
    for name, program, pitched in specifications:
        if pitched:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='synth', patch=f'patches/{name}.json'),
                    midi_program=program,
                    gain=1.0,
                    pan=0.0,
                    inserts=inserts.get(name, []),
                )
            )
        else:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='drum_kit', kit='twin_suns_drums.evilkit', base_note=36),
                    midi_program=0,
                    gain=1.0,
                    pan=0.0,
                )
            )

    tracks = [
        dict(name=name, instrument=instrument, notes=[])
        for name, instrument in [
            ('Intro Bell', 0),
            ('Slow Bass', 1),
            ('GlockenBlocks', 2),
            ('Shimmer Arp', 3),
            ('Drop Bass', 4),
            ('Max Nasty', 5),
            ('Twin Drums', 6),
            ('melody', 7),
            ('bass', 9),
            ('dirge', 10),
            ('stinger', 7),
            ('jam', 7),
            ('movement', 11),
        ]
    ]
    t_bell, t_sbass, t_glock, t_shimmer, t_dbass, t_nasty, t_drums = tracks[:7]
    t_melody, t_bass, t_dirge, t_stinger, t_jam, t_move = tracks[7:]

    # Four-bar phrases of the song: key, start tick, duration ticks.
    bell_phrase = [
        (64, 0, 960), (76, 960, 960), (72, 1920, 480), (71, 2400, 480), (69, 2880, 480), (71, 3360, 480),
        (64, 3840, 960), (76, 4800, 960), (72, 5760, 480), (74, 6240, 480), (71, 6720, 480), (69, 7200, 480),
    ]
    bass_phrase = [
        (40, 0, 960), (48, 960, 1440), (47, 2400, 240), (45, 2640, 240), (43, 2880, 480), (45, 3360, 480),
        (40, 3840, 960), (48, 4800, 1440), (47, 6240, 240), (45, 6480, 240), (43, 6720, 240), (45, 6960, 240),
        (47, 7200, 240), (45, 7440, 240),
    ]
    glocken_phrase = [
        (84, 0, 1440), (83, 1440, 1440), (81, 2880, 960), (84, 3840, 1440), (83, 5280, 1440), (88, 6720, 960),
    ]
    arp_phrase = [
        (84, 0, 240), (88, 240, 240), (91, 480, 240), (96, 720, 240), (95, 960, 480), (93, 1440, 480),
        (91, 1920, 480), (93, 2400, 240), (95, 2640, 240), (96, 2880, 240), (95, 3120, 240), (93, 3360, 240),
        (91, 3600, 240), (84, 3840, 240), (88, 4080, 240), (91, 4320, 240), (96, 4560, 240), (95, 4800, 480),
        (93, 5280, 480), (91, 5760, 480), (93, 6240, 240), (95, 6480, 240), (96, 6720, 480), (100, 7200, 480),
    ]
    # Sixteenth steps of each pad, one row a bar.
    slow_beat = [
        {KICK: [0, 14], SNARE: [8], CLOSED_HAT: [0, 4, 8, 12]},
        {KICK: [0, 4], SNARE: [8], CLOSED_HAT: [0, 4, 8, 12]},
        {KICK: [0, 14], SNARE: [8], CLOSED_HAT: [0, 4, 8, 12]},
        {KICK: [0, 4], SNARE: [8], CLOSED_HAT: [0, 4, 8], OPEN_HAT: [12]},
    ]
    drop_kicks = [0, 2, 3, 4, 6, 8, 10, 11, 12, 14]
    drop_hats = [0, 2, 3, 6, 8, 10, 11, 14]
    drop_beat = [
        {KICK: [step for step in drop_kicks if step != 3], CLOSED_HAT: drop_hats, CRASH_ONE: [0, 4, 8, 12]},
        {KICK: drop_kicks, CLOSED_HAT: [0, 2, 3, 6, 8, 9, 11, 14], CRASH_ONE: [0, 4], CRASH_TWO: [8, 10, 13, 15]},
        {KICK: drop_kicks, CLOSED_HAT: drop_hats, CRASH_ONE: [1, 4, 8, 12]},
        {KICK: drop_kicks, CLOSED_HAT: [0, 2, 3, 6, 8, 10, 11, 13], CRASH_ONE: [0, 4], CRASH_TWO: [8, 10, 11],
         RIDE: [12, 14]},
    ]
    for bar in drop_beat:
        bar.update({SNARE: [4, 12], OPEN_HAT: [4, 12]})

    # Seconds a pad is held and then released; each pair stays inside the pad's own sample.
    drum_budgets = {
        KICK: (0.25, 0.16),
        SNARE: (0.17, 0.04),
        CLOSED_HAT: (0.11, 0.03),
        OPEN_HAT: (0.12, 0.6),
        CRASH_ONE: (0.12, 1.0),
        CRASH_TWO: (0.12, 1.0),
        RIDE: (0.12, 0.8),
    }

    def add_phrase(track, phrase, bar, transpose=0):
        for key, start, duration in phrase:
            track['notes'].append(note(key + transpose, bar * BAR + start, duration, 127))

    def add_beat(beat, bar):
        for offset, pads in enumerate(beat):
            for pad, steps in pads.items():
                for step in steps:
                    t_drums['notes'].append(note(pad, (bar + offset) * BAR + step * SIXTEENTH, 110, 127))

    # Every section is a whole number of phrases. Bars here count from zero.
    for bar in (0, 4, 16, 20):
        add_phrase(t_bell, bell_phrase, bar)
        add_phrase(t_sbass, bass_phrase, bar)
    for bar in (4, 16, 20):
        add_phrase(t_glock, glocken_phrase, bar)
    for bar in (0, 4, 20):
        add_beat(slow_beat, bar)
    for bar in (8, 12, 24, 28):
        add_phrase(t_dbass, bass_phrase, bar)
        add_phrase(t_nasty, bass_phrase, bar, transpose=24)
        add_beat(drop_beat, bar)
    for bar in (12, 24, 28):
        add_phrase(t_shimmer, arp_phrase, bar)

    # A drum hit holds for its pad's budget, but ends where the same pad strikes again: the
    # engine's note-off releases every sounding voice of a key.
    hits = sorted(t_drums['notes'], key=lambda hit: (hit['pitch'], hit['start_tick']))
    for hit, following in zip(hits, hits[1:] + [None]):
        ticks = round(drum_budgets[hit['pitch']][0] * 960)
        if following and following['pitch'] == hit['pitch']:
            ticks = min(ticks, following['start_tick'] - hit['start_tick'])
        hit['duration_ticks'] = min(ticks, LOOP_END - hit['start_tick'])

    # 6 Cue tracks harmonized to {D, E, G, A} = [2, 4, 7, 9] (zero semitones or tritones vs backing)
    for index, key in enumerate([76, 79, 81, 86, 81, 79, 74, 76]):
        t_melody['notes'].append(note(key, index * 240, 96, 112))
    bass_cycle = [
        52, 52, 52, 52, 55, 57, 55, 57,
        55, 57, 62, 57, 55, 55, 57, 57,
        52, 52, 52, 52, 55, 57, 55, 57,
        55, 57, 62, 57, 55, 57, 62, 57,
    ]
    for step in range(LOOP_END // 240):
        t_bass['notes'].append(note(bass_cycle[step % len(bass_cycle)], step * 240, 240, 105))
    for key in [40, 45]:
        t_dirge['notes'].append(note(key, 0, 360, 110))
    for key in [74, 76, 79, 88]:
        t_stinger['notes'].append(note(key, 0, 480, 112))
    for index, key in enumerate([74, 76, 81, 79]):
        t_jam['notes'].append(note(key, index * 240, 100, 90))
    for index, key in enumerate([76, 79, 81, 74]):
        t_move['notes'].append(note(key, index * 240, 35, 75))

    # Strict self-checks before writing project/bank files.
    backing_tracks = tracks[:7]
    cue_tracks = tracks[7:]
    backing_pcs = {entry['pitch'] % 12 for tr in backing_tracks if tr['instrument'] != 6 for entry in tr['notes']}
    cue_pcs = {entry['pitch'] % 12 for tr in cue_tracks for entry in tr['notes']}
    assert backing_pcs == {0, 2, 4, 7, 9, 11}, f'unexpected backing_pcs: {sorted(backing_pcs)}'
    assert cue_pcs == {2, 4, 7, 9}, f'unexpected cue_pcs: {sorted(cue_pcs)}'
    for c in cue_pcs:
        for b in backing_pcs:
            assert (c + 12 - b) % 12 not in (1, 6, 11), f'clash cue={c} backing={b}'
    max_end = max(entry['start_tick'] + entry['duration_ticks'] for tr in tracks for entry in tr['notes'])
    assert max_end == LOOP_END, f'max_end={max_end}, expected {LOOP_END}'
    events = []
    for tr in backing_tracks:
        for entry in tr['notes']:
            events.append((entry['start_tick'], 1))
            events.append((entry['start_tick'] + entry['duration_ticks'], -1))
    events.sort(key=lambda pair: (pair[0], pair[1]))
    live = peak = 0
    for _, delta in events:
        live += delta
        peak = max(peak, live)
    assert peak <= 8, f'peak simultaneous background voices={peak} > 8'

    for tr in tracks:
        tr['notes'].sort(key=lambda entry: (entry['start_tick'], entry['pitch']))

    project = dict(
        format='midi-evil-project',
        version=2,
        name='Twin Suns',
        tempo_bpm=120,
        beats_per_bar=4,
        beat_unit=4,
        ticks_per_quarter=TPQ,
        sample_rate=SAMPLE_RATE,
        master_gain=0.8,
        instruments=instruments,
        tracks=tracks,
    )
    (SOURCE / 'twin_suns.evil').write_text(json.dumps(project, separators=(',', ':')) + '\n')

    presets, renders = [], []
    estimated_pcm_bytes = 0
    for index, (name, program, pitched) in enumerate(specifications):
        assert len(name.encode('ascii')) <= 19, f'preset name too long: {name}'
        key_max_ticks = {}
        for tr in tracks:
            if tr['instrument'] == index:
                for entry in tr['notes']:
                    p = entry['pitch']
                    key_max_ticks[p] = max(key_max_ticks.get(p, 0), entry['duration_ticks'])
        # Shared `melody` track plays on `foil_crunch` (index 8) when hitting armor bricks.
        if name == 'foil_crunch':
            for entry in t_melody['notes']:
                p = entry['pitch']
                key_max_ticks[p] = max(key_max_ticks.get(p, 0), entry['duration_ticks'])
        zones = []
        for key in sorted(key_max_ticks):
            max_ticks = key_max_ticks[key]
            filename = f'rendered/{name}_{key}.wav'
            if pitched:
                release_seconds = ring_seconds.get(name, 0.05)
                longest_note_seconds = round(max_ticks / 960.0 + 0.02, 4)
                # Ring time is rendered inside the note, so the release fades a sounding tail.
                render_ticks = max(480, max_ticks + 96 + round(ring_seconds.get(name, 0) * 960))
                estimated_pcm_bytes += int(render_ticks / 960.0 * SAMPLE_RATE * 2)
            else:
                longest_note_seconds, release_seconds = drum_budgets[key]
                render_ticks = max_ticks
                estimated_pcm_bytes += int((longest_note_seconds + release_seconds) * SAMPLE_RATE * 2)
            renders.append(dict(instrument=index, key=key, ticks=render_ticks, wav=filename))
            zones.append(dict(
                wav=filename,
                keys=[key, key],
                root=key,
                release_seconds=release_seconds,
                longest_note_seconds=longest_note_seconds,
            ))
        if pitched:
            presets.append(dict(name=name, bank=0, program=program, zones=zones))
        else:
            presets.append(dict(name='Twin Suns drums', bank=128, program=0, zones=zones))

    save(SOURCE / 'bank.json', dict(version=1, name='Twin Suns', copyright='Original AI synthesis; Be Insiculous; CC0-1.0', presets=presets))
    save(SOURCE / 'render.json', dict(
        seed=7200,
        sample_rate=SAMPLE_RATE,
        velocity=127,
        gain=0.8,
        backing_pitch_classes=sorted(backing_pcs),
        cue_pitch_classes=sorted(cue_pcs),
        renders=renders,
    ))
    print(f'Twin Suns authored: {len(renders)} zones, peak_bg_voices={peak}, est_pcm={estimated_pcm_bytes} B')


if __name__ == '__main__':
    main()
