use crate::{Cue, Side};

#[doc = "What hand placement asks for now."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Placing {
    #[default]
    #[doc = "Put the left pointing finger on its key."]
    Left,
    #[doc = "Put the right pointing finger on its key."]
    Right,
    #[doc = "Hold both keys down together."]
    Both,
    #[doc = "Both fingers are placed."]
    Ready,
}

#[doc = "The hand placement screen: what it asks and which keys are down."]
#[derive(Debug, Clone, Copy, Default)]
pub struct Hands {
    placing: Placing,
    held: [bool; 2],
}

impl Hands {
    #[doc = "What is asked for now."]
    #[must_use]
    pub const fn placing(&self) -> Placing {
        self.placing
    }

    #[doc = "True while the key of one side is down."]
    #[must_use]
    pub const fn held(&self, side: Side) -> bool {
        let [left, right] = self.held;
        match side {
            Side::Left => left,
            Side::Right => right,
        }
    }

    pub(crate) const fn hold(&mut self, side: Side, down: bool) {
        let [left, right] = self.held;
        self.held = match side {
            Side::Left => [down, right],
            Side::Right => [left, down],
        };
    }

    pub(crate) fn press(&mut self, side: Side) -> Option<Cue> {
        self.hold(side, true);
        let next = self.after(side)?;
        self.placing = next;
        Some(Cue::Placed)
    }

    fn after(self, side: Side) -> Option<Placing> {
        match (self.placing, side) {
            (Placing::Ready, _) => None,
            _ if self.held == [true, true] => Some(Placing::Ready),
            (Placing::Left, Side::Left) => Some(Placing::Right),
            (Placing::Right, Side::Right) => Some(Placing::Both),
            _ => None,
        }
    }
}
