use super::ball::{Ball, STEP_MS};
use super::{Bricks, SERVE_MS, STAFF, Wall};
use crate::Cue;
use crate::arcade::Rules;
use crate::run::Run;
use crate::spark::{Burst, Spot};

const DASH: i32 = 1_100;
const IDLE: u32 = 2;
const FEW: usize = 8;
const FLATTEST: i32 = 90;
const NEARER: i32 = 55;
const STEEPEST: i32 = 80;

impl Rules for Wall {
    fn press(&mut self, key: u8, run: &mut Run) -> Option<Cue> {
        self.type_key(key, run)
    }

    fn tick(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        self.age(ms);
        self.menace(ms, run);
        let caught = self.fall(ms, run);
        let flown = self.fly(ms, run);
        flown.or(caught)
    }

    fn unleash(&mut self, run: &mut Run) {
        self.burn(12);
        if let Some(guard) = &self.guard {
            self.wound((guard.at, 3), run);
        }
    }

    fn cleared(&self) -> bool {
        self.guard.as_ref().map_or_else(|| self.bricks.standing().is_empty(), |held| held.hits == 0)
    }

    fn wanted(&self) -> Option<u8> {
        self.next_key()
    }
}

impl Wall {
    fn age(&mut self, ms: u32) {
        self.long = self.long.saturating_sub(ms);
        self.slow = self.slow.saturating_sub(ms);
        self.goal = self.next_catch().unwrap_or(self.goal);
        let reach = DASH * i32::try_from(ms).unwrap_or(0);
        self.hero += (self.goal - self.hero).clamp(-reach, reach);
        self.owed += ms;
    }

    fn fly(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        self.serve(ms, run);
        let mut cue = None;
        while self.owed >= STEP_MS {
            self.owed -= STEP_MS;
            cue = self.step(run).or(cue);
        }
        cue
    }

    fn serve(&mut self, ms: u32, run: &mut Run) {
        self.wait = self.wait.saturating_sub(ms);
        if self.wait == 0 && self.balls.len() < self.crew {
            self.wait = SERVE_MS * 2;
            let aside = i32::try_from(run.rng.below(100)).unwrap_or(50) - 50;
            let from = (self.hero, STAFF - 4_000);
            self.balls.push(Ball::served(from, (aside, -self.pace())));
        }
    }

    fn step(&mut self, run: &mut Run) -> Option<Cue> {
        let mut balls = std::mem::take(&mut self.balls);
        let cue = balls.iter_mut().fold(None, |cue, ball| self.guide(ball, run).or(cue));
        let before = balls.len();
        balls.retain(|ball| !ball.lost());
        self.balls = balls;
        if self.balls.len() < before { Some(self.dropped(run)) } else { cue }
    }

    #[doc = "The last ball lost costs a life; a ball lost while others fly drains focus."]
    fn dropped(&mut self, run: &mut Run) -> Cue {
        self.wait = SERVE_MS * 2;
        match self.balls.len() {
            0 => self.beaten(run),
            left if left >= self.crew => Cue::Bounce,
            _ => fumbled(run),
        }
    }

    fn beaten(&mut self, run: &mut Run) -> Cue {
        (self.returns, self.idle) = (0, 0);
        self.drops.clear();
        run.pain((self.hero, STAFF + 10_000))
    }

    fn guide(&mut self, ball: &mut Ball, run: &mut Run) -> Option<Cue> {
        if let Some(at) = ball.step(&|at| self.solid(at)) {
            self.idle = 0;
            return Some(self.smite((at, ball), run));
        }
        ball.meets_staff().then_some(())?;
        self.hero = if ball.claimed { self.stand(ball.at.0) } else { self.hero };
        let near = (ball.at.0 - self.hero).abs() <= self.half();
        near.then(|| self.launch(ball, run))
    }

    fn launch(&mut self, ball: &mut Ball, run: &mut Run) -> Cue {
        self.returns += 1;
        self.idle += 1;
        let (lean, pace) = (self.lean(ball, run), self.pace());
        let across = pace * lean / 100;
        ball.speed = (across, -(pace * pace - across * across).max(1).isqrt());
        ball.claimed = false;
        Cue::Bounce
    }

    fn lean(&self, ball: &Ball, run: &mut Run) -> i32 {
        if self.idle > IDLE || self.bricks.standing().len() <= FEW {
            return self.lean_to_brick(ball.at, run);
        }
        (ball.at.0 - self.hero) * STEEPEST / self.half()
    }

    #[doc = "The lean that sends the ball at a brick still standing, so no wall is left half broken for ever."]
    fn lean_to_brick(&self, from: Spot, run: &mut Run) -> i32 {
        let left = self.bricks.standing();
        let aimed = Bricks::middle(run.rng.pick(&left));
        let (x, y) = self.guard.as_ref().map_or(aimed, |guard| guard.at);
        let (over, up) = (i64::from(x - from.0), i64::from(from.1 - y).max(1));
        let far = (over * over + up * up).isqrt().max(1);
        let lean = i32::try_from(over * 100 / far).unwrap_or(0);
        if lean.abs() > FLATTEST { lean.signum() * NEARER } else { lean }
    }

    fn smite(&mut self, (at, ball): (Spot, &mut Ball), run: &mut Run) -> Cue {
        ball.burning = ball.burning.saturating_sub(1);
        match self.bricks.at(at) {
            Some(place) => self.crack((place, force_of(ball)), run),
            None => self.ring((at, ball), run),
        }
    }

    fn ring(&mut self, (at, ball): (Spot, &mut Ball), run: &mut Run) -> Cue {
        let force = force_of(ball);
        if let Some(guard) = self.guard.as_ref().filter(|held| force > 1 || held.covers(ball.at)) {
            guard.repel(ball);
        }
        ball.burning = 0;
        self.wound((at, force), run)
    }

    fn crack(&mut self, (place, force): (usize, u32), run: &mut Run) -> Cue {
        let mark = self.bricks.batter(place, force);
        if self.bricks.stands(place) {
            run.win(Bricks::middle(place), (Burst::Hit, 10));
            return Cue::Bounce;
        }
        run.win(Bricks::middle(place), (Burst::Down, 50));
        self.drop_from(place, run);
        if mark == b'*' { self.explode(place, run) } else { Cue::Break }
    }

    fn blast(&mut self, place: usize, run: &mut Run) {
        if self.bricks.stands(place) {
            self.crack((place, BLAST), run);
        }
    }

    fn explode(&mut self, place: usize, run: &mut Run) -> Cue {
        for near in Bricks::around(place) {
            self.blast(near, run);
        }
        Cue::Knockout
    }
}

#[doc = "A brick next to a bomb goes too, however many hits it takes."]
const BLAST: u32 = 9;

const fn force_of(ball: &Ball) -> u32 {
    if ball.burning > 0 { 3 } else { 1 }
}

const fn fumbled(run: &mut Run) -> Cue {
    run.record.tally.combo = 0;
    run.worn()
}
