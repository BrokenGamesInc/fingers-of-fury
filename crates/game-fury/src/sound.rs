use crate::synth::{Note, note, wav};
use game_core::Cue;
use quad_snd::{AudioContext, PlaySoundParams, Sound};

const CUES: [(Cue, [Note; 2]); 5] = [
    (Cue::Good, [note(880, 25), note(1320, 30)]),
    (Cue::Knockout, [note(330, 40), note(990, 90)]),
    (Cue::Wrong, [note(196, 50), note(147, 70)]),
    (Cue::Hurt, [note(165, 90), note(90, 180)]),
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
