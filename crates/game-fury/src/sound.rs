use crate::synth::{Note, note, wav};
use game_core::Cue;
use quad_snd::{AudioContext, PlaySoundParams, Sound};

const CUES: [(Cue, [Note; 2]); 5] = [
    (Cue::Placed, [note(523, 60), note(784, 90)]),
    (Cue::Catch, [note(660, 50), note(990, 90)]),
    (Cue::Wrong, [note(196, 80), note(147, 120)]),
    (Cue::Drop, [note(165, 90), note(110, 140)]),
    (Cue::Clear, [note(784, 120), note(1047, 260)]),
];

pub(crate) struct Speaker {
    context: AudioContext,
    sounds: Vec<(Cue, Sound)>,
    pub(crate) muted: bool,
}

impl Speaker {
    pub(crate) fn new() -> Self {
        let context = AudioContext::new();
        let load = |(cue, notes): &(Cue, [Note; 2])| (*cue, Sound::load(&context, &wav(notes)));
        let sounds = CUES.iter().map(load).collect();
        Self { context, sounds, muted: false }
    }

    pub(crate) fn play(&self, cue: Cue) {
        let found = self.sounds.iter().find(|(held, _)| *held == cue);
        if let Some((_, sound)) = found.filter(|_| !self.muted) {
            sound.play(&self.context, PlaySoundParams::default());
        }
    }
}
