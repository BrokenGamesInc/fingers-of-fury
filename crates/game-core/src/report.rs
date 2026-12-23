use crate::fight::{Fight, Mode};
use crate::{Quiz, Tally};

const PASS_KNOCKOUTS: u32 = 25;
const PASS_ACCURACY: u32 = 85;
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
            (97.., 80..) => b'S',
            (93.., 50..) => b'A',
            (85.., _) => b'B',
            (70.., _) => b'C',
            _ => b'D',
        }
    }

    pub(crate) fn of_quiz(quiz: &Quiz) -> Self {
        let tally = quiz.tally.clone();
        let passed = quiz.passed();
        Self { lesson: quiz.lesson, mode: None, passed, score: 0, knockouts: 0, tally }
    }

    pub(crate) fn of_fight(fight: &Fight) -> Self {
        let record = &fight.record;
        let (score, knockouts, tally) = (record.score, record.knockouts, record.tally.clone());
        let (lesson, mode) = (fight.lesson, Some(fight.mode));
        Self { lesson, mode, passed: passed(fight), score, knockouts, tally }
    }
}

fn passed(fight: &Fight) -> bool {
    let accuracy = fight.record.tally.accuracy();
    match fight.mode {
        Mode::Spar => accuracy >= SPAR_ACCURACY && fight.record.knockouts >= 12,
        Mode::Real => accuracy >= PASS_ACCURACY && fight.record.knockouts >= PASS_KNOCKOUTS,
    }
}
