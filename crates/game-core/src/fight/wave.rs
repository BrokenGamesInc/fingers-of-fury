use super::{Card, Fight, Mode};
use crate::Cue;
use crate::data::{lesson_count, text};
use crate::foe::Kind;

const BOSS_WAVE: u32 = 3;
const LIFE_BONUS: u32 = 10_000;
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
        let table = text(&format!("waves{}", self.lean.grade_at(self.keys_lesson()) + 1));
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
        self.go_on();
        Some(Cue::Clear)
    }

    fn go_on(&mut self) {
        self.done = self.wave == BOSS_WAVE && self.lean.last == Some(self.keys_lesson());
        if self.last_boss() && !self.lean.practice() {
            self.crown();
        } else if self.done {
            self.stage += 1;
        } else {
            self.next_wave();
        }
    }

    const fn reward_wave(&mut self) {
        self.bonus = if self.field.hurt { 0 } else { 1000 * (self.stage + 1) };
        self.record.gain(self.bonus);
    }

    fn last_boss(&self) -> bool {
        self.wave == BOSS_WAVE && self.keys_lesson() + 1 == lesson_count()
    }

    const fn crown(&mut self) {
        self.champion = true;
        self.record.gain(LIFE_BONUS * self.record.lives);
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
