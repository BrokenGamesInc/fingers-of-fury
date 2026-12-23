const RATE: u32 = 44_100;
const LOUD: i32 = 5000;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Note {
    pub(crate) hertz: u32,
    pub(crate) ms: u32,
}

pub(crate) const fn note(hertz: u32, ms: u32) -> Note {
    Note { hertz, ms }
}

fn sample(at: u32, all: u32, hertz: u32) -> i16 {
    let fade = i64::from(LOUD) * i64::from(all - at) / i64::from(all.max(1));
    let high = (u64::from(at) * u64::from(hertz) * 2 / u64::from(RATE)) % 2 == 0;
    let level = if high { fade } else { -fade };
    i16::try_from(level).unwrap_or(0)
}

fn samples(notes: &[Note]) -> Vec<i16> {
    let tone = |note: &Note| {
        let all = RATE * note.ms / 1000;
        let hertz = note.hertz;
        (0..all).map(move |at| sample(at, all, hertz))
    };
    notes.iter().flat_map(tone).collect()
}

// https://learn.microsoft.com/en-us/windows/win32/xaudio2/resource-interchange-file-format--riff-
fn header(bytes: u32) -> Vec<u8> {
    let mut wav = b"RIFF".to_vec();
    wav.extend((bytes + 36).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(format());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    wav
}

fn format() -> Vec<u8> {
    let mut held = vec![16, 0, 0, 0, 1, 0, 1, 0];
    held.extend(RATE.to_le_bytes());
    held.extend((RATE * 2).to_le_bytes());
    held.extend([2, 0, 16, 0]);
    held
}

pub(crate) fn wav(notes: &[Note]) -> Vec<u8> {
    let held = samples(notes);
    let mut wav = header(u32::try_from(held.len() * 2).unwrap_or(0));
    wav.extend(held.iter().flat_map(|level| level.to_le_bytes()));
    wav
}
