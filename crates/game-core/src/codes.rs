use crate::Cue;
use crate::arcade::Rules;
use crate::data::{clean, near};
use crate::run::Run;

const DRAWS: u32 = 40;

#[doc = "Takes a key against the codes in sight and says whether it was right. A wrong key that starts another code still starts it, so a slip costs but never blocks."]
fn judge(typed: &mut Vec<u8>, key: u8, codes: &[Vec<u8>]) -> bool {
    typed.push(key);
    let right = going(typed, codes);
    if !right {
        typed.clear();
        typed.extend(Some(key).filter(|key| going(&[*key], codes)));
    }
    right
}

fn going(typed: &[u8], codes: &[Vec<u8>]) -> bool {
    codes.iter().any(|code| code.starts_with(typed))
}

#[doc = "A code as it can be typed: one that is not in sight is an impossible one."]
pub(crate) fn shown(code: &[u8]) -> Vec<u8> {
    if code.is_empty() { vec![0] } else { code.to_vec() }
}

#[doc = "The codes in sight and the key that should be typed next."]
type Sight = (Vec<Vec<u8>>, Option<u8>);

#[doc = "With several codes to choose from, a wrong first key is only laid to the most urgent one when the two keys are close."]
#[doc = ""]
#[doc = "Types a key and counts it once, right or wrong: gives the place of the code it ended, if any, and the sound of the key."]
fn enter(
    typed: &mut Vec<u8>,
    (key, (codes, wanted)): (u8, Sight),
    run: &mut Run,
) -> (Option<usize>, Cue) {
    let begun = !typed.is_empty();
    let meant = wanted.filter(|wanted| begun || near(*wanted, key));
    let cue = if judge(typed, key, &codes) { run.right() } else { run.wrong(meant) };
    (ended(typed, &codes), cue)
}

fn ended(typed: &mut Vec<u8>, codes: &[Vec<u8>]) -> Option<usize> {
    let at = codes.iter().position(|code| code == typed)?;
    typed.clear();
    Some(at)
}

#[doc = "A board whose goals are reached by typing their codes."]
pub(crate) trait Coded: Rules {
    #[doc = "The codes in sight."]
    fn codes(&self) -> Vec<Vec<u8>>;

    #[doc = "The keys typed of a code."]
    fn buffer(&mut self) -> &mut Vec<u8>;

    #[doc = "Does what the code at a place in the list is for."]
    fn reach(&mut self, at: usize, run: &mut Run) -> Cue;

    #[doc = "Types a key. A slip is heard even when it ended a code."]
    fn type_key(&mut self, key: u8, run: &mut Run) -> Cue {
        let sight = (self.codes(), self.wanted());
        let (ended, cue) = enter(self.buffer(), (key, sight), run);
        let deed = ended.map(|at| self.reach(at, run));
        deed.filter(|_| cue == Cue::Good).unwrap_or(cue)
    }
}

#[doc = "Forgets what was typed once no code in sight starts with it."]
pub(crate) fn tidy(typed: &mut Vec<u8>, codes: &[Vec<u8>]) {
    if !going(typed, codes) {
        typed.clear();
    }
}

#[doc = "How long a code has to be so that several of them fit the keys and leave some keys wrong."]
pub(crate) fn length_for(run: &Run) -> usize {
    match (run.keys().len(), run.grade()) {
        (..=2, _) => 3,
        (3..=4, _) | (_, 5..) => 2,
        _ => 1,
    }
}

#[doc = "A new code that starts no other code and that no other code starts."]
pub(crate) fn fresh(run: &mut Run, length: usize, others: &[Vec<u8>]) -> Vec<u8> {
    let drawn = (0..DRAWS).map(|_| draw(run, length)).find(|code| fits(code, others));
    drawn.unwrap_or_else(|| spare(run, length, others))
}

#[doc = "The code for when luck finds none: one of the shortest starts still free, made as long as asked."]
fn spare(run: &mut Run, length: usize, others: &[Vec<u8>]) -> Vec<u8> {
    let (keys, pool) = (run.keys(), run.pool());
    let free = (1..=length).map(|size| free_starts(&keys, size, others));
    let free = free.into_iter().find(|held| !held.is_empty()).unwrap_or_default();
    let start = free.get(run.rng.below(free.len())).cloned().unwrap_or_default();
    let short = length - start.len();
    let mut whole = (0..DRAWS).map(|_| [start.clone(), pool.chain(short, &mut run.rng)].concat());
    whole.find(|code| clean(code)).unwrap_or(start)
}

fn free_starts(keys: &[u8], size: usize, others: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let longer = |held: Vec<Vec<u8>>| -> Vec<Vec<u8>> {
        held.iter().flat_map(|code| keys.iter().map(|key| [code, &[*key][..]].concat())).collect()
    };
    let mut held = (0..size).fold(vec![Vec::new()], |held, _| longer(held));
    held.retain(|code| fits(code, others));
    held
}

fn fits(code: &[u8], others: &[Vec<u8>]) -> bool {
    let apart = |other: &Vec<u8>| !other.starts_with(code) && !code.starts_with(other);
    clean(code) && others.iter().all(apart)
}

fn draw(run: &mut Run, length: usize) -> Vec<u8> {
    let pool = run.pool();
    let words = pool.words(length);
    let enough = words.len() > if pool.practice { 0 } else { 3 };
    if length > 1 && enough && run.rng.below(2) == 0 {
        return run.rng.pick(&words).to_vec();
    }
    pool.chain(length, &mut run.rng)
}
