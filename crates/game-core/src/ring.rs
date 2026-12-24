#[doc = "The place of a thing in a list, from 0."]
pub(crate) fn place<T: PartialEq>(list: &[T], held: &T) -> usize {
    list.iter().position(|other| other == held).unwrap_or(0)
}

#[doc = "A place one step on in a ring of so many, whatever the size of the jump."]
pub(crate) fn turned(at: usize, by: isize, count: usize) -> usize {
    (at + count).saturating_add_signed(by.signum()).checked_rem(count).unwrap_or(0)
}

#[doc = "The next thing in a list that goes round."]
pub(crate) fn next<T: Copy + PartialEq>(list: &[T], held: T, by: isize) -> T {
    list.get(turned(place(list, &held), by, list.len())).copied().unwrap_or(held)
}
