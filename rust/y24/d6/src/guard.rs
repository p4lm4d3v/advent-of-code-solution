use glam::IVec2;

use crate::direction::Direction;

#[derive(Default, Clone)]
pub struct Guard {
    pos: IVec2,
    direction: Direction,
}

impl Guard {
    pub fn new(x: i32, y: i32, dir: Direction) -> Self {
        Self {
            pos: IVec2::new(x, y),
            direction: dir,
        }
    }

    pub fn pos(&self) -> IVec2 {
        self.pos
    }

    pub fn set_pos(&mut self, pos: IVec2) {
        self.pos = pos;
    }

    pub fn dir(&self) -> &Direction {
        &self.direction
    }

    pub fn next_pos(&self) -> IVec2 {
        self.pos + self.direction.get()
    }

    pub fn rotate(&mut self) {
        self.direction = match self.direction {
            Direction::Up => Direction::Right,
            Direction::Down => Direction::Left,
            Direction::Right => Direction::Down,
            Direction::Left => Direction::Up,
            Direction::None => Direction::None,
        }
    }

    pub fn walk(&mut self) {
        let pos = self.direction.get();
        self.pos.x += pos.x;
        self.pos.y += pos.y;
    }
}
