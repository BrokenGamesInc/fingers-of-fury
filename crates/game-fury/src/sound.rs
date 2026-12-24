use crate::synth::{Note, note, wav};
use game_core::Cue;
use quad_snd::{AudioContext, PlaySoundParams, Sound};

const RISE: [u32; 5] = [100, 112, 126, 141, 159];

const CUES: [(Cue, [Note; 2]); 11] = [
    (Cue::Good, [note(880, 25), note(1320, 30)]),
    (Cue::Knockout, [note(330, 40), note(990, 90)]),
    (Cue::Wrong, [note(196, 50), note(147, 70)]),
    (Cue::Hurt, [note(165, 90), note(90, 180)]),
    (Cue::Clear, [note(784, 120), note(1047, 260)]),
    (Cue::Fury, [note(110, 160), note(1760, 200)]),
    (Cue::Step, [note(82, 28), note(73, 20)]),
    (Cue::Munch, [note(494, 16), note(392, 16)]),
    (Cue::Bounce, [note(440, 18), note(660, 18)]),
    (Cue::Break, [note(523, 22), note(784, 40)]),
    (Cue::Gift, [note(1047, 60), note(1568, 120)]),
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
}

impl Speaker {
    pub(crate) fn new() -> Self {
        let context = AudioContext::new();
        let load = |&(cue, notes, step): &(Cue, [Note; 2], usize)| {
            (cue, step, Sound::load(&context, &wav(&notes)))
        };
        let sounds = variants().iter().map(load).collect();
        Self { context, sounds }
    }

    #[doc = "Plays a cue, higher for a longer combo, or nothing when there is no pitch because the sound is off."]
    pub(crate) fn play(&self, cue: Cue, combo: Option<u32>) {
        let Some(combo) = combo else { return };
        let step = usize::try_from(combo).unwrap_or(0).min(RISE.len() - 1);
        let found = self.sounds.iter().find(|(held, at, _)| *held == cue && *at == step);
        if let Some((_, _, sound)) = found {
            sound.play(&self.context, PlaySoundParams::default());
        }
    }
}
