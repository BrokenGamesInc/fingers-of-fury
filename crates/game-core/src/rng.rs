use crate::Side;

const LONGEST_RUN: u8 = 3;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Rng {
    state: u64,
    last: Side,
    run: u8,
}

impl Rng {
    pub(crate) const fn new(seed: u64) -> Self {
        Self { state: seed | 1, last: Side::Left, run: 0 }
    }

    // https://www.jstatsoft.org/article/view/v008i14
    const fn bit(&mut self) -> bool {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state & 0x100 != 0
    }

    pub(crate) fn side(&mut self) -> Side {
        let drawn = if self.bit() { Side::Right } else { Side::Left };
        let side = if drawn == self.last && self.run >= LONGEST_RUN { other(drawn) } else { drawn };
        self.run = if side == self.last { self.run + 1 } else { 1 };
        self.last = side;
        side
    }
}

const fn other(side: Side) -> Side {
    match side {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}
