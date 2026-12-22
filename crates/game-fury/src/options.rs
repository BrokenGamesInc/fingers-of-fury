#![doc = "The two settings the options page holds: the window size and the keyboard layout."]

#[doc = "The three window sizes the window setting walks through, in the pixels the API counts."]
pub(crate) const SIZES: [(u16, u16); 3] = [(960, 600), (1280, 720), (640, 400)];

#[doc = "The two keyboard layouts the layout setting walks through."]
pub(crate) const LAYOUTS: [&str; 2] = ["QWERTY", "DVORAK"];

#[doc = "What the options page holds: the window size and the layout."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Held {
    #[doc = "Which window size the window setting is on."]
    pub size: usize,
    #[doc = "Which keyboard layout the layout setting is on."]
    pub layout: usize,
}

impl Held {
    #[doc = "The size one place of the window setting holds, in the pixels the API counts."]
    #[must_use]
    pub(crate) fn size_at(self) -> (u16, u16) {
        SIZES.get(self.size).copied().unwrap_or_default()
    }

    #[doc = "The layout one place of the layout setting holds."]
    #[must_use]
    pub(crate) fn layout_at(self) -> &'static str {
        LAYOUTS.get(self.layout).copied().unwrap_or("QWERTY")
    }

    #[doc = "True while the layout setting is on Dvorak."]
    #[must_use]
    pub(crate) const fn dvorak(self) -> bool {
        self.layout == 1
    }

    #[doc = "The setting one press of its key walks the options page on to."]
    #[must_use]
    pub(crate) fn turned(self, name: &str) -> Self {
        match name {
            "WINDOW" => Self { size: next_of(self.size, SIZES.len()), ..self },
            _ => Self { layout: next_of(self.layout, LAYOUTS.len()), ..self },
        }
    }
}

#[doc = "The place one setting walks on to, back to the first past its last."]
#[must_use]
const fn next_of(at: usize, count: usize) -> usize {
    if at + 1 < count { at + 1 } else { 0 }
}
