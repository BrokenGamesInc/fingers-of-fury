#[doc = "A place on the board, in thousandths of a pixel of a 320 by 180 screen."]
pub type Spot = (i32, i32);

#[doc = "What a flash on the board stands for."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Burst {
    #[doc = "Something was struck and holds."]
    Hit,
    #[doc = "Something fell."]
    Down,
    #[doc = "A risky hit that paid extra."]
    Close,
    #[doc = "Something good was picked up."]
    Gift,
    #[doc = "The hero was hurt."]
    Hurt,
}

#[doc = "A flash on the board, for the front end to animate."]
#[derive(Debug, Clone, Copy)]
pub struct Spark {
    #[doc = "Where it is."]
    pub at: Spot,
    #[doc = "What it stands for."]
    pub burst: Burst,
    #[doc = "Points won there."]
    pub points: u32,
    #[doc = "Milliseconds since it lit."]
    pub age: u32,
}
