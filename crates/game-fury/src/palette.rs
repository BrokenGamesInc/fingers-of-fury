pub(crate) type Colour = [f32; 4];

pub(crate) const NIGHT: Colour = [0.07, 0.07, 0.12, 1.0];
pub(crate) const HILL: Colour = [0.13, 0.14, 0.25, 1.0];
pub(crate) const INK: Colour = [0.95, 0.95, 0.98, 1.0];
pub(crate) const DIM: Colour = [0.45, 0.45, 0.56, 1.0];
pub(crate) const GOLD: Colour = [0.98, 0.78, 0.3, 1.0];
pub(crate) const BAD: Colour = [0.95, 0.35, 0.35, 1.0];
pub(crate) const GOOD: Colour = [0.24, 0.55, 0.36, 1.0];
pub(crate) const SHAKY: Colour = [0.72, 0.52, 0.16, 1.0];
pub(crate) const HARD: Colour = [0.78, 0.24, 0.26, 1.0];
pub(crate) const CAP: Colour = [0.2, 0.2, 0.32, 1.0];
pub(crate) const SKIN: Colour = [0.96, 0.8, 0.62, 1.0];
pub(crate) const FINGERS: [Colour; 8] = [
    [0.85, 0.45, 0.85, 1.0],
    [0.5, 0.5, 0.95, 1.0],
    [0.98, 0.65, 0.3, 1.0],
    [0.4, 0.85, 0.55, 1.0],
    [0.35, 0.75, 0.95, 1.0],
    [0.95, 0.45, 0.4, 1.0],
    [0.95, 0.9, 0.4, 1.0],
    [0.8, 0.55, 0.45, 1.0],
];

pub(crate) fn shaded(colour: Colour, by: f32) -> Colour {
    let [red, green, blue, solid] = colour;
    [(red * by).min(1.0), (green * by).min(1.0), (blue * by).min(1.0), solid]
}
