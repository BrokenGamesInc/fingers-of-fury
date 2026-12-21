#![doc = "The texts a frame draws, held for as long as the window stays open."]

#[doc = "One text, kept for the life of the window and drawn by every frame after it."]
#[must_use]
pub(crate) fn held_of(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

#[doc = "One count of text, kept for the life of the window and drawn by every frame after it."]
#[must_use]
pub(crate) fn held_digits(digits: u32) -> &'static str {
    held_of(&digits.to_string())
}
