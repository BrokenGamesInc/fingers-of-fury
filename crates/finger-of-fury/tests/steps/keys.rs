#![doc = "Reading the keys and scores out of what the game wrote."]

#[doc = "The key the last frame the game drew asked for."]
pub(crate) fn last_asked(wrote: &str) -> Option<u8> {
    let tail = wrote.rsplit("tap ").next()?;
    let letter = tail.chars().next()?;
    u8::try_from(letter).ok().filter(u8::is_ascii_alphabetic)
}

#[doc = "Every accuracy number the game reported, in the order it reported them."]
pub(crate) fn scores_of(wrote: &str) -> Vec<u32> {
    wrote
        .lines()
        .filter_map(|line| line.split("score ").nth(1))
        .filter_map(|tail| tail.split(' ').next())
        .filter_map(|word| word.parse::<u32>().ok())
        .collect()
}

#[doc = "The keys of the home row lesson."]
pub(crate) const HOME_ROW: [char; 9] = ['f', 'j', 'd', 'k', 's', 'l', 'a', 'g', 'h'];

#[doc = "Every key any lesson of the game teaches, taken from the game itself."]
#[must_use]
pub(crate) fn every_key() -> Vec<char> {
    let mut keys: Vec<char> = HOME_ROW.to_vec();
    for key in game_core::TOP_KEYS {
        keys.push(game_core::letter_of(key));
    }
    for key in game_core::BOTTOM_KEYS {
        keys.push(game_core::letter_of(key));
    }
    keys
}
