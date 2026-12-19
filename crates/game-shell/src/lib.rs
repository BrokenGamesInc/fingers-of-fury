#![doc = "Arithmetic helpers used by the shell while a lesson runs."]
#![forbid(unsafe_code)]

#[doc = "Adds two counts, or None past `u32::MAX`."]
#[must_use]
pub const fn add(left: u32, right: u32) -> Option<u32> {
    left.checked_add(right)
}

#[cfg(test)]
mod tests;
