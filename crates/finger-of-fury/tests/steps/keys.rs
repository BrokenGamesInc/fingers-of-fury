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
pub(crate) const HOME_ROW: [char; 7] = ['f', 'j', 'd', 'k', 's', 'l', 'a'];

#[doc = "Every key any lesson of the game teaches."]
#[must_use]
pub(crate) fn every_key() -> Vec<char> {
    let mut keys: Vec<char> = HOME_ROW.to_vec();
    for key in ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'] {
        keys.push(key);
    }
    for key in ['z', 'x', 'c', 'v', 'b', 'n', 'm'] {
        keys.push(key);
    }
    keys
}
