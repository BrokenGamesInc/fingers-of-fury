use crate::Side;
use crate::foe::{Foe, Kind};

#[doc = "One hit, for the front end to animate."]
#[derive(Debug, Clone, Copy)]
pub struct Blow {
    #[doc = "The key that struck, or none for the fury sweep."]
    pub key: Option<u8>,
    #[doc = "The side struck."]
    pub side: Side,
    #[doc = "How close the foe had come, in thousandths."]
    pub closeness: u32,
    #[doc = "The sort of foe."]
    pub kind: Kind,
    #[doc = "Points the hit won."]
    pub points: u32,
    #[doc = "True when the foe fell."]
    pub down: bool,
    #[doc = "Milliseconds since the hit."]
    pub age: u32,
}

impl Blow {
    #[doc = "A blow on a foe where it stands now, before it is known what it did."]
    pub(super) fn on(foe: &Foe) -> Self {
        let (side, closeness, kind) = (foe.side(), foe.closeness(), foe.kind);
        Self { key: None, side, closeness, kind, points: 0, down: false, age: 0 }
    }
}
