use crate::synth::{Note, note, wav};
use game_core::Cue;
use quad_snd::{AudioContext, PlaySoundParams, Sound};

const RISE: [u32; 5] = [100, 112, 126, 141, 159];

const CUES: [(Cue, [Note; 2]); 6] = [
    (Cue::Good, [note(880, 25), note(1320, 30)]),
    (Cue::Knockout, [note(330, 40), note(990, 90)]),
    (Cue::Wrong, [note(196, 50), note(147, 70)]),
    (Cue::Hurt, [note(165, 90), note(90, 180)]),
    (Cue::Clear, [note(784, 120), note(1047, 260)]),
    (Cue::Fury, [note(110, 160), note(1760, 200)]),
];

fn variants() -> Vec<(Cue, [Note; 2], usize)> {
    let raised = |(step, percent): (usize, &u32)| {
        let percent = *percent;
        let up = move |held: Note| note(held.hertz * percent / 100, held.ms);
        CUES.iter().map(move |(cue, notes)| (*cue, notes.map(up), step))
    };
    RISE.iter().enumerate().flat_map(raised).collect()
}

pub(crate) struct Speaker {
    context: AudioContext,
    sounds: Vec<(Cue, usize, Sound)>,
    pub(crate) muted: bool,
}

impl Speaker {
    pub(crate) fn new() -> Self {
        let context = AudioContext::new();
        let load = |&(cue, notes, step): &(Cue, [Note; 2], usize)| {
            (cue, step, Sound::load(&context, &wav(&notes)))
        };
        let sounds = variants().iter().map(load).collect();
        Self { context, sounds, muted: false }
    }

    pub(crate) fn play(&self, cue: Cue, combo: u32) {
        let step = usize::try_from(combo).unwrap_or(0).min(RISE.len() - 1);
        let found = self.sounds.iter().find(|(held, at, _)| *held == cue && *at == step);
        if let Some((_, _, sound)) = found.filter(|_| !self.muted) {
            sound.play(&self.context, PlaySoundParams::default());
        }
    }
}
