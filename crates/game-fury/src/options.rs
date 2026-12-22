#![doc = "The four settings the options page holds, and the text it draws them in."]

#[doc = "The three window sizes the window setting walks through, in the pixels the API counts."]
pub(crate) const SIZES: [(u32, u32); 3] = [(960, 600), (1280, 720), (640, 400)];

#[doc = "The two keyboard layouts the layout setting walks through."]
pub(crate) const LAYOUTS: [&str; 2] = ["QWERTY", "DVORAK"];

#[doc = "What the options page holds: sound, music, the window size and the layout."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Held {
    #[doc = "True while the sound setting is on."]
    pub sound: bool,
    #[doc = "True while the music setting is on."]
    pub music: bool,
    #[doc = "Which window size the window setting is on."]
    pub size: usize,
    #[doc = "Which keyboard layout the layout setting is on."]
    pub layout: usize,
}

impl Held {
    #[doc = "The settings held over the size the window setting is on."]
    #[must_use]
    pub(crate) const fn with_size(self, size: usize) -> Self {
        Self { size, ..self }
    }

    #[doc = "The size one place of the window setting holds, in the pixels the API counts."]
    #[must_use]
    pub(crate) fn size_at(self) -> (u32, u32) {
        let held = SIZES.get(self.size).copied();
        held.unwrap_or((0, 0))
    }

    #[doc = "The layout one place of the layout setting holds."]
    #[must_use]
    pub(crate) fn layout_at(self) -> &'static str {
        let held = LAYOUTS.get(self.layout).copied();
        held.unwrap_or("QWERTY")
    }
}

#[doc = "One setting of the options page, as the text the frame draws."]
#[must_use]
pub(crate) fn line_of(name: &str, held: &Held) -> String {
    match name {
        "SOUND" => toggle("SOUND", held.sound),
        "MUSIC" => toggle("MUSIC", held.music),
        "WINDOW" => window_of(held),
        _ => layout_of(held),
    }
}

#[doc = "One on or off setting of the options page, as the text the frame draws."]
#[must_use]
fn toggle(name: &'static str, on: bool) -> String {
    let state = if on { "ON" } else { "OFF" };
    format!("{name} {state}")
}

#[doc = "The window size the options page names, as the text the frame draws."]
#[must_use]
fn window_of(held: &Held) -> String {
    let (wide, tall) = held.size_at();
    format!("WINDOW {wide}X{tall}")
}

#[doc = "The keyboard layout the options page names, as the text the frame draws."]
#[must_use]
fn layout_of(held: &Held) -> String {
    format!("LAYOUT {}", held.layout_at())
}

#[doc = "The four settings the options page names, in the order it reads them."]
pub(crate) const NAMES: [&str; 4] = ["SOUND", "MUSIC", "WINDOW", "LAYOUT"];

impl Held {
    #[doc = "The setting one press of its key walks the options page on to."]
    #[must_use]
    pub(crate) fn turned(self, name: &str) -> Self {
        match name {
            "SOUND" => Self { sound: !self.sound, ..self },
            "MUSIC" => Self { music: !self.music, ..self },
            "WINDOW" => Self { size: next_of(self.size, SIZES.len() - 1), ..self },
            _ => Self { layout: next_of(self.layout, LAYOUTS.len()), ..self },
        }
    }
}

#[doc = "The place one setting walks on to, back to the first past its last."]
#[must_use]
const fn next_of(at: usize, count: usize) -> usize {
    if at + 1 < count { at + 1 } else { 0 }
}
