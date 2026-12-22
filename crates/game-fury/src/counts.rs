#![doc = "How a board count becomes a float the fit can scale by, without an as cast."]

#[doc = "A count of board pixels as cells, one pixel to one cell."]
#[must_use]
pub(crate) const fn cells_of(count: usize) -> f32 {
    if count < 10 {
        digit_of(count)
    } else {
        cells_of(count / 10).mul_add(10.0, digit_of(count % 10))
    }
}

#[doc = "One digit as a float."]
#[must_use]
const fn digit_of(digit: usize) -> f32 {
    match digit {
        0 => 0.0,
        1 => 1.0,
        2 => 2.0,
        3 => 3.0,
        4 => 4.0,
        _ => digit_high(digit),
    }
}

#[doc = "A digit from five to nine as a float."]
#[must_use]
const fn digit_high(digit: usize) -> f32 {
    match digit {
        5 => 5.0,
        6 => 6.0,
        7 => 7.0,
        8 => 8.0,
        _ => 9.0,
    }
}
