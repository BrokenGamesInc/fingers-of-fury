use crate::fight::{Fight, Mode};
use crate::{Quiz, Tally};

const SPAR_ACCURACY: u32 = 80;

#[doc = "How a test or a fight went."]
#[derive(Debug, Clone)]
pub struct Report {
    #[doc = "The lesson."]
    pub lesson: usize,
    #[doc = "The fight it was, or none for the test."]
    pub mode: Option<Mode>,
    #[doc = "True when the player may go on."]
    pub passed: bool,
    #[doc = "The level reached, from 1."]
    pub level: usize,
    #[doc = "True when the whole game was won."]
    pub champion: bool,
    #[doc = "Points won."]
    pub score: u32,
    #[doc = "Foes knocked out."]
    pub knockouts: u32,
    #[doc = "Presses made."]
    pub tally: Tally,
}

impl Report {
    #[doc = "A letter for how clean and fast the fighting was."]
    #[must_use]
    pub fn rank(&self) -> u8 {
        match (self.tally.accuracy(), self.tally.speed()) {
            (97.., 120..) => b'S',
            (93.., 70..) => b'A',
            (85.., _) => b'B',
            (70.., _) => b'C',
            _ => b'D',
        }
    }

    pub(crate) fn of_quiz(quiz: &Quiz) -> Self {
        let tally = quiz.tally.clone();
        let passed = quiz.passed();
        let (lesson, mode, level, champion) = (quiz.lesson, None, quiz.lesson + 1, false);
        Self { lesson, mode, passed, level, champion, score: 0, knockouts: 0, tally }
    }

    pub(crate) fn of_fight(fight: &Fight) -> Self {
        let record = &fight.record;
        let (score, knockouts, tally) = (record.score, record.knockouts, record.tally.clone());
        let (lesson, mode) = (fight.lesson, Some(fight.mode));
        let (passed, level, champion) = (passed(fight), fight.keys_lesson() + 1, fight.champion);
        Self { lesson, mode, passed, level, champion, score, knockouts, tally }
    }
}

fn passed(fight: &Fight) -> bool {
    match fight.mode {
        Mode::Spar => {
            fight.record.tally.accuracy() >= SPAR_ACCURACY && fight.record.knockouts >= 12
        }
        Mode::Real => fight.champion || fight.stage > 0,
    }
}
