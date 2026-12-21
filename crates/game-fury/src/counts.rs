#![doc = "How a board count becomes a float the fit can scale by, without an as cast."]

#[doc = "A count of board pixels as cells, one pixel to one cell."]
#[must_use]
pub(crate) const fn cells_of(count: usize) -> f32 {
    tens_of(count).mul_add(10.0, ones_of(count))
}

#[doc = "The tens of a count, as a float."]
#[must_use]
const fn tens_of(count: usize) -> f32 {
    float_of(count / 10)
}

#[doc = "The ones of a count, as a float."]
#[must_use]
const fn ones_of(count: usize) -> f32 {
    float_of(count % 10)
}

#[doc = "A count as a float, split at five so each arm stays short."]
#[must_use]
const fn float_of(count: usize) -> f32 {
    match count {
        0..=4 => float_low(count),
        5..=9 => float_high(count),
        _ => 0.0,
    }
}

#[doc = "A count under five as a float."]
#[must_use]
const fn float_low(count: usize) -> f32 {
    match count {
        0 => 0.0,
        1 => 1.0,
        2 => 2.0,
        3 => 3.0,
        _ => 4.0,
    }
}

#[doc = "A count from five to nine as a float."]
#[must_use]
const fn float_high(count: usize) -> f32 {
    match count {
        5 => 5.0,
        6 => 6.0,
        7 => 7.0,
        8 => 8.0,
        _ => 9.0,
    }
}
