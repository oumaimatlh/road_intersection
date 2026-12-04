// -------------------------
// ENUMS
// -------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Route {
    Straight,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq)]
pub enum LightState {
    Red,
    Green,
}