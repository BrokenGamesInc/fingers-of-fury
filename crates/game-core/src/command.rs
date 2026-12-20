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

#[doc = "The command a console byte stands for, or None when it is not a control byte."]
#[must_use]
pub const fn command_of(byte: u8) -> Option<Command> {
    match byte | 0x20 {
        b'x' => Some(Command::Quit),
        b'r' => Some(Command::Restart),
        b'?' => Some(Command::Help),
        _ => None,
    }
}

#[doc = "True when the byte names a control command rather than a lesson key."]
#[must_use]
pub const fn is_command(byte: u8) -> bool {
    command_of(byte).is_some()
}
