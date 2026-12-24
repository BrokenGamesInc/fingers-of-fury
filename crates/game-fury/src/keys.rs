use game_core::{Key, WORLD};
use miniquad::KeyCode;

const LETTERS: [KeyCode; 26] = [
    KeyCode::A,
    KeyCode::B,
    KeyCode::C,
    KeyCode::D,
    KeyCode::E,
    KeyCode::F,
    KeyCode::G,
    KeyCode::H,
    KeyCode::I,
    KeyCode::J,
    KeyCode::K,
    KeyCode::L,
    KeyCode::M,
    KeyCode::N,
    KeyCode::O,
    KeyCode::P,
    KeyCode::Q,
    KeyCode::R,
    KeyCode::S,
    KeyCode::T,
    KeyCode::U,
    KeyCode::V,
    KeyCode::W,
    KeyCode::X,
    KeyCode::Y,
    KeyCode::Z,
];

pub(crate) fn key_of(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Space | KeyCode::Enter => Some(Key::Space),
        KeyCode::Escape => Some(Key::Escape),
        KeyCode::Tab => Some(Key::Tab),
        _ => letter(code).or_else(|| mark(code)).or_else(|| arrow(code)),
    }
}

fn letter(code: KeyCode) -> Option<Key> {
    (b'A'..).zip(LETTERS).find(|(_, held)| *held == code).map(|(at, _)| Key::Letter(at))
}

fn mark(code: KeyCode) -> Option<Key> {
    let marks = [
        (KeyCode::Semicolon, b';'),
        (KeyCode::Comma, b','),
        (KeyCode::Period, b'.'),
        (KeyCode::Slash, b'/'),
    ];
    marks.iter().find(|(held, _)| *held == code).map(|(_, at)| Key::Letter(*at))
}

fn arrow(code: KeyCode) -> Option<Key> {
    let column = isize::try_from(WORLD).unwrap_or(1);
    let arrows =
        [(KeyCode::Up, -1), (KeyCode::Down, 1), (KeyCode::Left, -column), (KeyCode::Right, column)];
    arrows.iter().find(|(held, _)| *held == code).map(|(_, by)| Key::Move(*by))
}
