use glam::IVec2;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Direction {
    Up,
    Down,
    Right,
    Left,
    None,
}

impl Default for Direction {
    fn default() -> Self {
        Direction::None
    }
}

impl Direction {
    pub fn get(&self) -> IVec2 {
        match self {
            Direction::None => IVec2::new(0, 0),
            Direction::Up => IVec2::new(0, -1),
            Direction::Down => IVec2::new(0, 1),
            Direction::Right => IVec2::new(1, 0),
            Direction::Left => IVec2::new(-1, 0),
        }
    }
}
