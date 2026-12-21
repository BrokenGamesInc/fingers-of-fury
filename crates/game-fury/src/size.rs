#![doc = "The size of the window the board is drawn in, in the pixels the API holds."]

#[doc = "One past the largest size the API holds, the largest float the compare can hold."]
pub(crate) const CUT: f32 = 2_147_483_600.0;

#[doc = "The whole part of a size the API holds, clamped to its range."]
#[must_use]
pub(crate) const fn whole_of(whole: f32) -> i32 {
    let cut = CUT;
    if whole > cut { i32::MAX } else { floor_of(whole) }
}

#[doc = "The whole part of a size under the API range, at most the count range holds."]
#[must_use]
pub(crate) const fn floor_of(whole: f32) -> i32 {
    if whole > 0.0 { whole_bits_of(whole) } else { 0 }
}

#[doc = "The whole part of a positive size, read out of its bits."]
#[must_use]
const fn whole_bits_of(whole: f32) -> i32 {
    let held = whole.to_bits();
    let step = exponent_of(held).saturating_sub(127);
    if step > 23 { 0 } else { count_of(held, step) }
}

#[doc = "The exponent field of the bits of one float."]
#[must_use]
const fn exponent_of(held: u32) -> i32 {
    let field = (held >> 23) & 0xff;
    field.cast_signed()
}

#[doc = "The whole part of a positive float, given how far its exponent runs past one."]
#[must_use]
const fn count_of(held: u32, step: i32) -> i32 {
    let mantissa = held & 0x007f_ffff;
    let shift = 23 - step;
    let unit = 0x0080_0000 | mantissa;
    (unit >> shift.cast_unsigned()).cast_signed()
}
