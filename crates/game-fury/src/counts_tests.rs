#![doc = "Tests for the count to float step."]

use crate::counts::cells_of;

#[test]
fn a_count_below_ten_is_its_own_float() {
    for count in 0_u16..10 {
        assert_eq!(cells_of(usize::from(count)), f32::from(count), "one digit counts as itself");
    }
}

#[test]
fn a_count_of_ten_or_more_is_its_own_float() {
    for count in 10_u16..=999 {
        assert_eq!(
            cells_of(usize::from(count)),
            f32::from(count),
            "count {count} counts as itself"
        );
    }
}
