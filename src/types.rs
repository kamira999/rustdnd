#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vector2i{
    pub x: i32,
    pub y: i32,
}

impl Vector2i {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vector3i{
    pub x: i32,
    pub y: i32,
    pub z: i32,
}