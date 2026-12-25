#!/usr/bin/env python3
"""Author Twin Suns (32-bar 120 BPM E-minor atmospheric electro-breakbeat) for The Food Pyramid.

Explicit regeneration replaces hand-edited project and patch files under music-source/.
"""
import json
from pathlib import Path

SOURCE = Path(__file__).resolve().parent
TPQ = 480
BAR = 4 * TPQ
SIXTEENTH = 120
LOOP_END = 32 * BAR
SAMPLE_RATE = 32000

# Built-in Maxwell kit pads (base_note = 36)
KICK = 36
SNARE = 37
HH_CL = 38
HH_OP = 39
CRASH = 51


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
    nasty_mod_lanes = [
        dict(
            rate_hz=8.0,
            beats_per_cycle=0.25,
            phase_sync='beat',
            destination='sync_ratio',
            waveform='random_step',
            sync_ratio_depth=0.80,
        ),
        dict(
            rate_hz=6.0,
            beats_per_cycle=1.0 / 3.0,
            phase_sync='beat',
            destination='sync_ratio',
            waveform='saw_down',
            sync_ratio_depth=1.95,
        ),
        dict(
            rate_hz=1.0,
            beats_per_cycle=2.0,
            phase_sync='beat',
            destination='lfo_rate',
            waveform='square',
            target_lfo=2,
            lfo_rate_depth=1.0 / 3.0,
        ),
    ]

    patch_specs = [
        (
            'intro_bell',
            10,
            synth_patch(
                'intro_bell',
                7200,
                0.24,
                env(0.008, 1.10, 0.18, 0.15),
                oscillator_mode='mix',
                oscillators=[
                    osc('triangle', 440.0, 0.72, detune_cents=0.0),
                    osc('sine', 440.0, 0.30, detune_cents=2.5),
                ],
                filter=low_pass(1850.0, 0.28, 0.03, stages=2, key_tracking_ratio=0.65),
                filter_envelope=env(0.004, 0.45, 0.35, 0.15),
                lfo=dict(
                    rate_hz=0.65,
                    phase_sync='off',
                    destination='pitch',
                    waveform='sine',
                    depth_cents=3.0,
                    fade_in_seconds=0.15,
                ),
                delay=dict(
                    time_seconds=0.125,
                    feedback=0.20,
                    mix=0.20,
                    mode='stereo_cross',
                    right_time_ratio=0.75,
                    tail_seconds=0.15,
                ),
            ),
        ),
        (
            'slow_bass',
            38,
            synth_patch(
                'slow_bass',
                7201,
                0.25,
                env(0.005, 1.30, 0.15, 0.06),
                pitch_gain_per_octave=0.15,
                oscillator_mode='mix',
                oscillators=[
                    osc('saw_soft', 440.0, 0.88, detune_cents=12.0),
                    osc('triangle', 440.0, 0.16, detune_cents=710.0),
                    osc('sine', 440.0, 0.08, detune_cents=1210.0),
                ],
                filter=low_pass(285.0, 0.50, 0.12, stages=4, key_tracking_ratio=0.50),
                filter_envelope=env(0.002, 0.25, 0.28, 0.06),
            ),
        ),
        (
            'glocken_melody',
            14,
            synth_patch(
                'glocken_melody',
                7202,
                0.32,
                env(0.0, 0.0, 1.0, 0.16),
                duration_seconds=1.6,
                velocity_exponent=0.0,
                modal_one_shot=True,
                oscillator_mode='mix',
                oscillators=[osc('sine', 440.0, 0.0, detune_cents=-11.0)],
                modal_partials=[
                    modal(1.0, 0.115, 0.65, 0.22036),
                    modal(1.99, 0.070, 1.0, 0.91397),
                    modal(2.995, 0.055, 1.2, 0.37451),
                    modal(3.99, 0.020, 1.1, -0.34974),
                    modal(5.0, 0.0052489566, 1.2, -0.27798),
                    modal(6.0, 0.022, 1.0, -0.55646),
                    modal(8.0, 0.006, 1.2, -0.5),
                    modal(9.095, 0.009, 1.2, -0.50568),
                ],
            ),
        ),
        (
            'shimmer_arp',
            98,
            synth_patch(
                'shimmer_arp',
                7203,
                0.18,
                env(0.003, 0.55, 0.08, 0.06),
                oscillator_mode='mix',
                # Sine/triangle only keeps E7 (MIDI 100) free of Nyquist aliasing at 32 kHz.
                oscillators=[
                    osc('sine', 440.0, 0.80, detune_cents=0.0),
                    osc('triangle', 440.0, 0.30, detune_cents=0.0),
                ],
                filter=low_pass(11000.0, 0.20, 0.04, stages=2, key_tracking_ratio=0.45),
                delay=dict(
                    time_seconds=0.1875,
                    feedback=0.22,
                    mix=0.20,
                    mode='stereo_cross',
                    right_time_ratio=0.5,
                    tail_seconds=0.15,
                ),
            ),
        ),
        (
            'drop_bass',
            39,
            synth_patch(
                'drop_bass',
                7204,
                0.22,
                env(0.003, 0.30, 0.74, 0.05),
                pitch_gain_per_octave=0.35,
                oscillator_mode='mix',
                oscillators=[osc('saw', 440.0, 1.0, detune_cents=-1189.0)],
                filter=low_pass(500.0, 0.35, 0.22, stages=2, key_tracking_ratio=0.85),
                filter_envelope=env(0.002, 0.20, 0.25, 0.05),
                waveshaper=dict(drive=2.6, contour=0.0, level=0.56),
            ),
        ),
        (
            'max_nasty',
            80,
            synth_patch(
                'max_nasty',
                7205,
                0.21,
                env(0.003, 0.35, 0.74, 0.05),
                pitch_gain_per_octave=0.24,
                oscillator_mode='sync',
                oscillators=[osc('square', 440.0, 1.0, detune_cents=15.5)],
                sync=dict(ratio=1.25, modulation_octaves=True, dc_block_hz=7.5),
                filter=low_pass(10500.0, 0.0, 0.02, stages=4, key_tracking_ratio=0.75),
                lfo=dict(
                    rate_hz=10.4,
                    phase_sync='off',
                    destination='pitch',
                    waveform='sine',
                    depth_cents=5.0,
                ),
                modulation=nasty_mod_lanes,
                delay=dict(
                    time_seconds=0.1875,
                    feedback=0.20,
                    mix=0.20,
                    mode='stereo_cross',
                    right_time_ratio=0.5,
                    tail_seconds=0.15,
                ),
            ),
        ),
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

    maxwell_budgets = {
        KICK: (0.14, 0.10),
        SNARE: (0.09, 0.08),
        HH_CL: (0.025, 0.018),
        HH_OP: (0.18, 0.12),
        CRASH: (0.50, 0.25),
    }

    specifications = [
        ('intro_bell', 10, True),
        ('slow_bass', 38, True),
        ('glocken_melody', 14, True),
        ('shimmer_arp', 98, True),
        ('drop_bass', 39, True),
        ('max_nasty', 80, True),
        ('maxwell_drums', 0, False),
        ('brick_glass', 56, True),
        ('foil_crunch', 57, True),
        ('tong_bounce', 58, True),
        ('fallen_shelf', 47, True),
        ('tong_slide', 59, True),
    ]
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
                )
            )
        else:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='drum_kit', kit='maxwell', base_note=36),
                    midi_program=0,
                    gain=0.46,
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

    intro_bell_full = [
        (64, 0, 960, 108), (76, 960, 960, 104), (72, 1920, 480, 106),
        (71, 2400, 480, 102), (69, 2880, 480, 100), (71, 3360, 480, 118),
        (64, 3840, 960, 108), (76, 4800, 960, 104), (72, 5760, 480, 106),
        (74, 6240, 480, 104), (71, 6720, 480, 102), (69, 7200, 480, 100),
    ]
    intro_bell_soft = [
        (p, st, dur, 72 if (st == 3360 and p == 71) else vel)
        for p, st, dur, vel in intro_bell_full
    ]
    slow_bass_4bar = [
        (40, 0, 960, 114), (48, 960, 1200, 110), (47, 2400, 240, 108),
        (45, 2640, 240, 106), (43, 2880, 480, 112), (45, 3360, 480, 110),
        (40, 3840, 960, 114), (48, 4800, 1200, 110), (47, 6240, 240, 108),
        (45, 6480, 240, 106), (43, 6720, 240, 110), (45, 6960, 240, 108),
        (47, 7200, 240, 108), (45, 7440, 240, 110),
    ]
    glocken_4bar = [
        (84, 0, 1440, 104), (83, 1440, 1440, 102), (81, 2880, 960, 104),
        (84, 3840, 1440, 104), (83, 5280, 1440, 102), (88, 6720, 960, 108),
    ]
    shimmer_4bar = [
        (84, 0, 240, 96), (88, 240, 240, 94), (91, 480, 240, 98), (96, 720, 240, 100),
        (95, 960, 480, 102), (93, 1440, 480, 98),
        (91, 1920, 480, 96), (93, 2400, 240, 94), (95, 2640, 240, 98), (96, 2880, 240, 102),
        (95, 3120, 240, 98), (93, 3360, 240, 96), (91, 3600, 240, 94),
        (84, 3840, 240, 96), (88, 4080, 240, 94), (91, 4320, 240, 98), (96, 4560, 240, 100),
        (95, 4800, 480, 102), (93, 5280, 480, 98),
        (91, 5760, 480, 96), (93, 6240, 240, 94), (95, 6480, 240, 98), (96, 6720, 480, 102),
        (100, 7200, 480, 104),
    ]
    drop_bass_4bar = [
        (40, 0, 960, 124), (48, 960, 1440, 120), (47, 2400, 240, 116),
        (45, 2640, 240, 114), (43, 2880, 480, 118), (45, 3360, 480, 116),
        (40, 3840, 960, 124), (48, 4800, 1440, 120), (47, 6240, 240, 116),
        (45, 6480, 240, 114), (43, 6720, 240, 118), (45, 6960, 240, 114),
        (47, 7200, 240, 116), (45, 7440, 240, 116),
    ]

    def add_slow_drums(start_bar, num_bars):
        for offset_bar in range(num_bars):
            base = (start_bar + offset_bar) * BAR
            if offset_bar % 2 == 0:
                t_drums['notes'].extend([
                    note(KICK, base + 0, 120, 114),
                    note(HH_OP, base + 0, 150, 90),
                    note(SNARE, base + 960, 75, 112),
                    note(KICK, base + 1680, 120, 112),
                ])
            else:
                t_drums['notes'].extend([
                    note(KICK, base + 0, 120, 116),
                    note(HH_OP, base + 0, 150, 86),
                    note(KICK, base + 480, 120, 112),
                    note(SNARE, base + 960, 75, 112),
                    note(HH_OP, base + 1440, 150, 86),
                ])

    def add_drop_drums(start_bar, num_bars):
        common_hats = [0, 2, 3, 4, 6, 8, 10, 11, 12, 14]
        bar_patterns = [
            ([(0, 114), (2, 100), (3, 110), (6, 102), (8, 78), (10, 96), (11, 112), (14, 98)], common_hats),
            ([(0, 112), (2, 92), (3, 116), (6, 98), (8, 94), (10, 96), (11, 114), (14, 102)], common_hats + [9]),
        ]
        for offset_bar in range(num_bars):
            base = (start_bar + offset_bar) * BAR
            kicks, hats = bar_patterns[offset_bar % 2]
            for step, vel in kicks:
                t_drums['notes'].append(note(KICK, base + step * SIXTEENTH, 110, vel))
            for step in (4, 12):
                t_drums['notes'].append(note(SNARE, base + step * SIXTEENTH, 75, 120))
            for step in sorted(hats):
                t_drums['notes'].append(note(HH_CL, base + step * SIXTEENTH, 20, 90 if step in (0, 4, 8, 12) else 80))

    # Bars 1-4 (0..3): Intro Bell + Slow Bass + Halftime Slow Drums
    for p, st, dur, vel in intro_bell_full:
        t_bell['notes'].append(note(p, st, dur, vel))
    for p, st, dur, vel in slow_bass_4bar:
        t_sbass['notes'].append(note(p, st, dur, vel))
    add_slow_drums(0, 4)

    # Bars 5-8 (4..7): Intro Bell + GlockenBlocks + Slow Bass + Slow Drums + Bar 8 snare fill
    for p, st, dur, vel in intro_bell_full:
        t_bell['notes'].append(note(p, 4 * BAR + st, dur, vel))
    for p, st, dur, vel in glocken_4bar:
        t_glock['notes'].append(note(p, 4 * BAR + st, dur, vel))
    for p, st, dur, vel in slow_bass_4bar:
        t_sbass['notes'].append(note(p, 4 * BAR + st, dur, vel))
    add_slow_drums(4, 4)
    for off in (1440, 1560, 1680, 1800):
        t_drums['notes'].append(note(SNARE, 7 * BAR + off, 70, 96 + (off - 1440) // 20))

    # Bars 9-16 (8..15): Drop 1A & 1B (Breakbeat + Drop Bass + +1-oct Max Nasty + Shimmer Arp in 13-16)
    for bar_idx in (8, 12):
        t_drums['notes'].append(note(CRASH, bar_idx * BAR, 480, 110))
    add_drop_drums(8, 8)
    for repeat_bar in (8, 12):
        base = repeat_bar * BAR
        for p, st, dur, vel in drop_bass_4bar:
            t_dbass['notes'].append(note(p, base + st, dur, vel))
            # +24 semitones on MIDI plays E4..C5 (+1 octave above original low Max Nasty riff).
            t_nasty['notes'].append(note(p + 24, base + st, dur, min(124, vel)))
    for p, st, dur, vel in shimmer_4bar:
        t_shimmer['notes'].append(note(p, 12 * BAR + st, dur, vel))

    # Bars 17-24 (16..23): Atmospheric Halftime Break (drums rest 17-20, return 21-24)
    t_drums['notes'].append(note(CRASH, 16 * BAR, 480, 108))
    for repeat_bar in (16, 20):
        base = repeat_bar * BAR
        for p, st, dur, vel in intro_bell_soft:
            t_bell['notes'].append(note(p, base + st, dur, vel))
        for p, st, dur, vel in glocken_4bar:
            t_glock['notes'].append(note(p, base + st, dur, vel))
        for p, st, dur, vel in slow_bass_4bar:
            t_sbass['notes'].append(note(p, base + st, dur, vel))
    add_slow_drums(20, 4)
    for off in (1440, 1560, 1680, 1800):
        t_drums['notes'].append(note(SNARE, 23 * BAR + off, 70, 96 + (off - 1440) // 20))

    # Bars 25-32 (24..31): Drop 2 Climax (reprise ending cleanly on tick 61440)
    for bar_idx in (24, 28):
        t_drums['notes'].append(note(CRASH, bar_idx * BAR, 480, 112))
    add_drop_drums(24, 8)
    for repeat_bar in (24, 28):
        base = repeat_bar * BAR
        for p, st, dur, vel in drop_bass_4bar:
            t_dbass['notes'].append(note(p, base + st, dur, vel))
            t_nasty['notes'].append(note(p + 24, base + st, dur, min(124, vel)))
        for p, st, dur, vel in intro_bell_full:
            t_bell['notes'].append(note(p, base + st, dur, vel))
        for p, st, dur, vel in shimmer_4bar:
            t_shimmer['notes'].append(note(p, base + st, dur, vel))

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
                if name == 'glocken_melody':
                    release_seconds = 0.16
                    render_ticks = max(1536, max_ticks + 192)
                elif name == 'intro_bell':
                    release_seconds = 0.15
                    render_ticks = max(480, max_ticks + 96)
                else:
                    release_seconds = 0.05
                    render_ticks = max(480, max_ticks + 96)
                longest_note_seconds = round(max_ticks / 960.0 + 0.02, 4)
                estimated_pcm_bytes += int((render_ticks / 960.0 + release_seconds) * SAMPLE_RATE * 2)
            else:
                longest_note_seconds, release_seconds = maxwell_budgets[key]
                render_ticks = max(180, max_ticks + 48)
                estimated_pcm_bytes += int((longest_note_seconds + release_seconds + 0.04) * SAMPLE_RATE * 2)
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
