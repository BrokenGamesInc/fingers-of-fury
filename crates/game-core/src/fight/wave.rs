use super::{Card, Fight, Mode};
use crate::Cue;
use crate::data::text;
use crate::foe::Kind;

const BOSS_WAVE: u32 = 3;
const CARD_MS: u32 = 1400;
const STAGE_CARD_MS: u32 = 2600;

impl Fight {
    pub(super) fn open(&mut self) {
        let mut queue: Vec<Kind> = self.plan().bytes().map(kind_of).collect();
        queue.reverse();
        self.field.queue = queue;
        self.field.hurt = false;
        self.card = (self.mode == Mode::Real).then(|| self.title());
    }

    fn plan(&self) -> &'static str {
        if self.mode == Mode::Spar {
            return text("spar");
        }
        let table = if self.stage == 0 { text("first") } else { text("later") };
        table.split(',').nth(usize::try_from(self.wave).unwrap_or(0)).unwrap_or("B")
    }

    const fn title(&self) -> (Card, u32) {
        match self.wave {
            0 => (Card::Stage, STAGE_CARD_MS),
            BOSS_WAVE => (Card::Boss, CARD_MS),
            _ => (Card::Wave, CARD_MS),
        }
    }

    pub(super) fn close_wave(&mut self) -> Option<Cue> {
        let cleared = self.field.queue.is_empty() && self.foes.is_empty();
        if self.mode == Mode::Spar || !cleared || self.record.lives == 0 {
            return None;
        }
        self.reward_wave();
        self.next_wave();
        Some(Cue::Clear)
    }

    const fn reward_wave(&mut self) {
        self.bonus = if self.field.hurt { 0 } else { 1000 * (self.stage + 1) };
        self.record.gain(self.bonus);
    }

    fn next_wave(&mut self) {
        self.wave += 1;
        if self.wave > BOSS_WAVE {
            self.wave = 0;
            self.stage += 1;
        }
        self.open();
    }
}

const fn kind_of(mark: u8) -> Kind {
    match mark {
        b'r' => Kind::Runner,
        b'G' => Kind::Guard,
        b'd' => Kind::Dodger,
        b'B' => Kind::Boss,
        _ => Kind::Grunt,
    }
}
