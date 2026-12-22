#[doc = "What the console asked for beyond typing a lesson key."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Command {
    #[doc = "The byte was a lesson key, so the lesson moves."]
    #[default]
    None,
    #[doc = "The byte asked to quit, so the loop stops."]
    Quit,
    #[doc = "The byte asked to start the lesson again."]
    Restart,
    #[doc = "The byte asked what the keys do."]
    Help,
}

#[doc = "The byte the Escape key sends."]
const ESCAPE: u8 = 0x1b;

#[doc = "The byte Ctrl-C sends."]
const INTERRUPT: u8 = 0x03;

#[doc = "The command a console byte stands for, or None when it is a lesson key or no key at all."]
#[doc = "No letter is a command, because every letter is a key some lesson asks for."]
#[must_use]
pub const fn command_of(byte: u8) -> Option<Command> {
    match byte {
        b'.' | ESCAPE | INTERRUPT => Some(Command::Quit),
        b'!' => Some(Command::Restart),
        b'?' => Some(Command::Help),
        _ => None,
    }
}
