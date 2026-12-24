use crate::fight::{Fight, Mode};
use crate::record::Record;
use crate::{Arcade, Cabinet, Cue, Drill, Finding, Key, Practice, Quiz, Tally};

const SPAR_ACCURACY: u32 = 80;
const READ_MS: u32 = 600;

#[doc = "What a report is about."]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Task {
    #[doc = "A lesson, an exercise or a game."]
    #[default]
    Lesson,
    #[doc = "A warm-up over old keys."]
    Review,
    #[doc = "A scroll of sentences."]
    Scroll,
}

#[doc = "How a test or a fight went."]
#[derive(Debug, Clone, Default)]
pub struct Report {
    #[doc = "The lesson."]
    pub lesson: usize,
    #[doc = "The game it was."]
    pub cabinet: Cabinet,
    #[doc = "The fight it was, or none for the test."]
    pub mode: Option<Mode>,
    #[doc = "True when the player may go on."]
    pub passed: bool,
    #[doc = "The level reached, from 1."]
    pub level: usize,
    #[doc = "True when the whole game was won."]
    pub champion: bool,
    #[doc = "True on the way from lesson to lesson, false for a run of the player's own choice."]
    pub guided: bool,
    #[doc = "Points won."]
    pub score: u32,
    #[doc = "Foes knocked out."]
    pub knockouts: u32,
    #[doc = "Presses made."]
    pub tally: Tally,
    #[doc = "Prompts of a test that were right at the first press, or none for anything else."]
    pub first_try: Option<u32>,
    #[doc = "What was typed when it was no lesson, exercise or game."]
    pub task: Task,
    #[doc = "Lessons still to learn."]
    pub unlearned: usize,
    #[doc = "The keys that failed a test."]
    pub missed: Vec<u8>,
    #[doc = "Milliseconds it has been on screen."]
    pub age: u32,
    #[doc = "What the player finds hardest now."]
    pub finding: Option<Finding>,
    #[doc = "The practice it closes, if it was one."]
    pub practice: Option<Practice>,
    #[doc = "How the thing practised went this time."]
    pub now: Option<u32>,
}

impl Report {
    #[doc = "True once it has been up long enough that a key press is meant for it."]
    #[must_use]
    pub const fn ready(&self) -> bool {
        self.age >= READ_MS
    }

    #[doc = "What the player should practise next. A practice asks for nothing more."]
    #[must_use]
    pub fn advice(&self) -> Option<Finding> {
        self.finding.filter(|_| self.practice.is_none())
    }

    pub(crate) fn closes(&self, key: Key) -> bool {
        self.ready() && (key == Key::Space || (key == Key::Tab && self.advice().is_some()))
    }

    pub(crate) const fn wait(&mut self, ms: u32) -> Option<Cue> {
        self.age = self.age.saturating_add(ms);
        None
    }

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

    fn blank(tally: &Tally) -> Self {
        Self { level: 1, tally: tally.clone(), ..Self::default() }
    }

    fn of_record(record: &Record) -> Self {
        let (score, knockouts, mode) = (record.score, record.knockouts, Some(Mode::Real));
        Self { mode, score, knockouts, ..Self::blank(&record.tally) }
    }

    pub(crate) fn of_quiz(quiz: &Quiz) -> Self {
        let (lesson, level) = (quiz.lesson, quiz.lesson + 1);
        let (passed, missed, first_try) = (quiz.passed(), quiz.missed(), Some(quiz.first_try));
        let task = if quiz.review { Task::Review } else { Task::Lesson };
        Self { lesson, passed, level, first_try, task, missed, ..Self::blank(&quiz.tally) }
    }

    pub(crate) fn of_drill(drill: &Drill) -> Self {
        let task = if drill.scroll { Task::Scroll } else { Task::Lesson };
        Self { passed: drill.clean >= Drill::goal(), task, ..Self::blank(&drill.tally) }
    }

    pub(crate) fn of_fight(fight: &Fight) -> Self {
        let (lesson, mode, champion) = (fight.lesson, Some(fight.mode), fight.champion);
        let (passed, level) = (passed(fight), fight.keys_lesson() + 1);
        Self { lesson, mode, passed, level, champion, ..Self::of_record(&fight.record) }
    }

    pub(crate) fn of_run(arcade: &Arcade) -> Self {
        let (run, cabinet) = (&arcade.run, arcade.cabinet);
        let (lesson, level, champion) = (run.lesson, run.level() + 1, run.champion);
        let (mode, clean) = (Some(run.mode), run.record.tally.accuracy() >= SPAR_ACCURACY);
        let passed = if run.mode == Mode::Spar { clean } else { champion || run.stage > 0 };
        Self { lesson, cabinet, mode, passed, level, champion, ..Self::of_record(&run.record) }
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
