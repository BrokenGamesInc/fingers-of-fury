const TOP: u32 = 100;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Pace {
    heat: u32,
    cap: u32,
}

impl Pace {
    pub(crate) const fn new(heat: u32, cap: u32) -> Self {
        Self { heat, cap }
    }

    pub(crate) const fn heat(self) -> u32 {
        self.heat
    }

    pub(crate) fn judge(&mut self, closeness: u32, floor: u32) {
        let heat = match closeness {
            0..450 => self.heat + 3,
            450..700 => self.heat + 1,
            _ => self.heat.saturating_sub(2),
        };
        self.heat = heat.max(floor).min(self.cap);
    }

    pub(crate) const fn cooler(&mut self, by: u32) {
        self.heat = self.heat.saturating_sub(by);
    }

    pub(crate) fn travel_ms(self, knockouts: u32) -> u32 {
        let overdrive = knockouts.saturating_sub(40) * 25;
        (6500 - self.heat.min(TOP) * 40).saturating_sub(overdrive).max(1400)
    }

    pub(crate) fn spawn_ms(self) -> u32 {
        2200 - self.heat.min(TOP) * 16
    }

    pub(crate) const fn least(self) -> usize {
        match self.heat {
            0..12 => 1,
            12..55 => 2,
            _ => 3,
        }
    }

    pub(crate) const fn crowd(self) -> usize {
        match self.heat {
            0..25 => 2,
            25..50 => 3,
            50..75 => 4,
            _ => 5,
        }
    }

    pub(crate) const fn longest(self) -> usize {
        match self.heat {
            0..20 => 1,
            20..45 => 2,
            45..70 => 3,
            _ => 4,
        }
    }
}
