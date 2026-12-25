#!/usr/bin/env python3
"""Author Shelf Breaker: original E-minor breakbeat, with independent game cues."""
import json
from pathlib import Path

SOURCE = Path(__file__).resolve().parent


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def note(key, tick, duration=120, velocity=96):
    return dict(pitch=key, start_tick=tick, duration_ticks=duration, velocity=velocity)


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


def synth_patch(name, seed, gain, envelope, **extra):
    patch = dict(
        name=name,
        sample_rate=32000,
        seed=seed,
        gain=gain,
        duration_seconds=1.2,
        pitch_tracking=True,
        envelope=envelope,
    )
    patch.update(extra)
    return patch


def main():
    # Original NanoStudio-derived synthesis specs: keep exact MIDI programs, keys, and timings.
    patch_specs = [
        (
            'shelf_bass',
            0,
            synth_patch(
                'shelf_bass',
                7200,
                0.26,
                env(0.002, 0.21, 0.12),
                oscillator_mode='sync',
                oscillators=[osc('square', 440.0, 0.95, detune_cents=6.0)],
                sync=dict(ratio=1.25, modulation_octaves=True, dc_block_hz=9.0),
                filter=low_pass(1250.0, 1.35, 0.30, stages=4, key_tracking_ratio=0.75),
                filter_envelope=env(0.002, 0.18, 0.14),
                waveshaper=dict(drive=2.0, contour=0.0, level=0.62),
            ),
        ),
        (
            'rising_glass',
            1,
            synth_patch(
                'rising_glass',
                7201,
                0.21,
                env(0.002, 0.15, 0.12),
                oscillator_mode='sync',
                oscillators=[osc('saw', 440.0, 0.86)],
                sync=dict(ratio=2.4, modulation_octaves=True, dc_block_hz=15.0),
                filter=low_pass(2600.0, 1.3, 0.32, stages=4, key_tracking_ratio=0.55),
                filter_envelope=env(0.002, 0.14, 0.15),
            ),
        ),
        (
            'dust_chord',
            2,
            synth_patch(
                'dust_chord',
                7202,
                0.14,
                env(0.003, 0.20, 0.08),
                oscillator_mode='mix',
                oscillators=[
                    osc('saw_soft', 440.0, 0.65, detune_cents=-6.0),
                    osc('pulse30', 440.0, 0.55, detune_cents=6.0),
                ],
                filter=low_pass(1950.0, 1.0, 0.24, stages=4, key_tracking_ratio=0.5),
            ),
        ),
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
                oscillators=[
                    osc('square_triangle', 440.0, 0.88, detune_cents=700.0),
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
                    osc('square_triangle', 110.0, 0.52, detune_cents=700.0),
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

    drum_specs = {
        'break_kick': ('maxwell', 36, 0.74, 0.09, 0.12),
        'break_snare': ('maxwell', 37, 0.56, 0.09, 0.09),
        # Maxwell Shaker is pad 10; base_note 32 maps MIDI key 42 directly to pad 10.
        'shaker': ('maxwell', 32, 0.32, 0.04, 0.04),
    }

    specifications = [
        ('shelf_bass', 0, True),
        ('rising_glass', 1, True),
        ('dust_chord', 2, True),
        ('break_kick', 0, False),
        ('break_snare', 0, False),
        ('shaker', 0, False),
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
            kit_name, base_note, gain, _, _ = drum_specs[name]
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='drum_kit', kit=kit_name, base_note=base_note),
                    midi_program=program,
                    gain=gain,
                    pan=0.0,
                )
            )

    tracks = [dict(name=name, instrument=instrument, notes=[]) for name, instrument in
              [('Foundation', 0), ('Staircase', 1), ('Shelves', 2), ('Kick', 3), ('Snare', 4),
               ('Shaker', 5), ('melody', 6), ('bass', 8), ('dirge', 9), ('stinger', 6),
               ('jam', 6), ('movement', 10)]]
    # The hook climbs in clipped sixteenths, then answers with long descending thirds.
    hooks = [
        [(0,64,120),(120,67,120),(240,71,120),(480,74,300),(1080,71,120),(1320,67,360)],
        [(240,64,120),(360,67,120),(480,71,360),(1080,74,180),(1440,76,360)],
        [(0,79,180),(360,76,180),(720,74,360),(1320,71,120),(1560,67,240)],
        [(120,71,120),(240,74,120),(480,76,480),(1200,67,240),(1680,64,240)],
        [(0,76,120),(120,79,120),(240,83,120),(480,86,360),(1200,83,180),(1560,79,180)],
        [(240,74,180),(600,79,300),(1080,76,180),(1440,71,360)],
        [(0,83,240),(480,79,120),(600,76,120),(960,74,360),(1560,71,240)],
        [(0,67,120),(120,71,120),(240,74,120),(480,76,600),(1320,71,240),(1680,64,240)],
    ]
    for bar in range(32):
        start = bar * 1920
        reduced = 16 <= bar < 24
        for offset, key, duration in [(0,40,240),(600,47,120),(840,40,120),(1200,50,180),(1560,43,120),(1800,47,120)]:
            if not reduced or offset in (0,1200):
                tracks[0]['notes'].append(note(key,start+offset,duration,108 if offset==0 else 88))
        if not reduced or bar % 2 == 0:
            for offset, key, duration in hooks[bar % 4 + (4 if 8 <= bar < 16 else 0)]:
                tracks[1]['notes'].append(note(key,start+offset,duration,92 if bar>=24 else 80))
        for offset in ([960] if reduced else [360,1320]):
            for key in [52,59,62]:
                tracks[2]['notes'].append(note(key,start+offset,240,60))
        for offset in ([0,1200] if reduced else [0,360,840,1200,1680]):
            tracks[3]['notes'].append(note(36,start+offset,90,116 if offset in (0,1200) else 85))
        for offset in [480,1440]:
            tracks[4]['notes'].append(note(38,start+offset,90,115))
        if not reduced:
            for offset in [660,1740]:
                tracks[4]['notes'].append(note(38,start+offset,45,48))
        for step in range(16):
            if (not reduced and step % 4 != 3) or step in (2,6,10,14):
                tracks[5]['notes'].append(note(42,start+step*120,35,68 if step%2==0 else 42))
        if bar % 8 == 7:
            for offset in [1560,1680,1800,1860]:
                tracks[4]['notes'].append(note(38,start+offset,45,65+(offset-1560)//10))
        for step in range(8):
            tracks[7]['notes'].append(note([52,55,59,62][(step+bar)%4],start+step*240,240,105))
    tracks[0]['notes'].append(note(40,61320,120,110))
    for index, key in enumerate([76,79,83,86,83,79,74,76]):
        tracks[6]['notes'].append(note(key,index*240,96,112))
    for key in [40,47]:
        tracks[8]['notes'].append(note(key,0,360,110))
    for key in [76,79,83,86]:
        tracks[9]['notes'].append(note(key,0,480,112))
    for index, key in enumerate([71,74,79,76]):
        tracks[10]['notes'].append(note(key,index*240,100,90))
    for index, key in enumerate([76,79,83,74]):
        tracks[11]['notes'].append(note(key,index*240,35,75))
    project = dict(format='midi-evil-project',version=2,name='Shelf Breaker',tempo_bpm=140,
                   beats_per_bar=4,beat_unit=4,ticks_per_quarter=480,sample_rate=32000,
                   master_gain=0.8,instruments=instruments,tracks=tracks)
    (SOURCE/'shelf_breaker.evil').write_text(json.dumps(project,separators=(',',':'))+'\n')
    presets, renders = [], []
    for index, (name, program, pitched) in enumerate(specifications):
        keys = sorted({entry['pitch'] for track in tracks if track['instrument']==index for entry in track['notes']})
        if name == 'foil_crunch':
            keys = sorted({entry['pitch'] for entry in tracks[6]['notes']})
        zones = []
        for key in keys:
            filename = f'rendered/{name}_{key}.wav'
            renders.append(dict(instrument=index,key=key,ticks=960,wav=filename))
            if pitched:
                longest_note_seconds = 0.54
                release_seconds = 0.05
            else:
                _, _, _, longest_note_seconds, release_seconds = drum_specs[name]
            zones.append(dict(wav=filename,keys=[key,key],root=key,
                              release_seconds=release_seconds,
                              longest_note_seconds=longest_note_seconds))
        if pitched:
            presets.append(dict(name=name,bank=0,program=program,zones=zones))
        else:
            percussion = next((preset for preset in presets if preset['bank']==128),None)
            if percussion is None:
                percussion = dict(name='Shelf drums',bank=128,program=0,zones=[])
                presets.append(percussion)
            percussion['zones'].extend(zones)
    save(SOURCE/'bank.json',dict(version=1,name='Shelf Breaker',copyright='Original AI synthesis; Be Insiculous; CC0-1.0',presets=presets))
    save(SOURCE/'render.json',dict(seed=7200,sample_rate=32000,velocity=127,gain=0.8,
                                  backing_pitch_classes=[2,4,7,11],cue_pitch_classes=[2,4,7,11],renders=renders))


if __name__ == '__main__':
    main()
