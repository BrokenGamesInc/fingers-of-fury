use crate::font::ORDER;
use game_core::text;

const PAGES: [&str; 94] = [
    "yourkeys", "item0", "item1", "item2", "item3", "item4", "item5", "item6", "item7", "start",
    "begin", "about1", "about2", "about3", "about4", "about7", "about8", "item8", "on", "off",
    "move", "stars", "nextup", "fornext", "forshaky", "fornew", "credit0", "credit1", "credit2",
    "credit3", "swap", "miss", "slow", "finger", "row", "row0", "row1", "row2", "jumps",
    "jumpname", "rush", "rushname", "early", "keysof", "nothing", "goon", "made", "choose", "then",
    "good", "soso", "hard", "unmet", "lines", "drilled", "trained", "before", "now", "ms",
    "practise", "measured", "finger1", "finger2", "finger3", "finger4", "finger5", "finger6",
    "homeF", "homeJ", "press", "hold", "relearn", "firsttry", "of", "need", "unsaved", "renew0",
    "renew1", "renew2", "renew3", "scrolled", "stall", "trick", "typed", "scroll", "warmed",
    "warmup", "pupil", "paused", "resume", "sweep", "twin", "feel", "scrolls",
];

#[test]
fn every_letter_of_the_game_text_is_in_the_font() {
    let names = ["title", "pick", "best", "hold", "bump", "press", "homeF", "homeJ"];
    let arcade = ["level", "wave", "boss", "newkeys", "flawless", "fury", "unleash", "close", "hi"];
    let more = ["home", "reach", "quiz", "quizfail", "practice", "score", "combo", "focus"];
    let last = ["accuracy", "speed", "chain", "rank", "won", "lost", "ready", "again"];
    let rest = ["next", "back", "sound", "finger0", "finger7", "words", "lessons", "passed"];
    let places = ["world0", "world1", "world2", "boss0", "boss1", "boss2", "champion", "master"];
    let games = (0..4).flat_map(|game| ["game", "how", "tip"].map(|name| format!("{name}{game}")));
    let games: Vec<String> = games.chain((1..4).map(|game| format!("chief{game}"))).collect();
    let games = games.iter().map(String::as_str).chain(["flip"]).chain(PAGES);
    let names = names.into_iter().chain(places).chain(["up", "down"]).chain(games);
    for name in names.chain(arcade).chain(more).chain(last).chain(rest) {
        let drawable =
            |byte: u8| byte == b' ' || ORDER.contains(&byte) || (name == "scrolls" && byte == b'|');
        assert!(!text(name).is_empty() && text(name).bytes().all(drawable), "{name}");
    }
}
