use std::collections::HashSet;

use direction::Direction;
use glam::IVec2;
use guard::Guard;
use object::Object;

#[derive(Default)]
pub struct Map(Vec<Vec<char>>);

impl Map {
    pub fn from(input: &str) -> Self {
        let mut map: Vec<Vec<char>> = vec![];
        let lines: Vec<&str> = input.lines().collect();

        for line in lines {
            let line = line.trim();
            let chars = line.chars().collect();
            map.push(chars);
        }

        Self(map)
    }

    pub fn find_guard(&self) -> Guard {
        for (i, line) in self.0.iter().enumerate() {
            for (j, &cell) in line.iter().enumerate() {
                if cell == '^' {
                    return Guard::new(j as i32, i as i32, Direction::Up);
                }
            }
        }
        return Guard::new(-1, -1, Direction::None);
    }

    pub fn find_objects(&self) -> HashSet<Object> {
        let mut objects = HashSet::new();
        for (i, line) in self.0.iter().enumerate() {
            for (j, &cell) in line.iter().enumerate() {
                if cell == '#' {
                    let object = [j as i32, i as i32];
                    objects.insert(object);
                }
            }
        }
        objects
    }

    pub fn guard_in_map(&self, pos: IVec2) -> bool {
        let height = self.0.len() as i32;
        let width = self.0[0].len() as i32;
        pos.y >= 0 && pos.y < height && pos.x >= 0 && pos.x < width
    }

    pub fn get_xs(&self) -> i32 {
        let mut counter = 0;
        for line in self.0.iter() {
            for &cell in line.iter() {
                if cell == 'x' {
                    counter += 1;
                }
            }
        }
        counter
    }

    pub fn set(&mut self, pos: IVec2, s: char) {
        self.0[pos.y as usize][pos.x as usize] = s;
    }

    pub fn size(&self) -> (i32, i32) {
        let w = self.0[0].len() as i32;
        let h = self.0.len() as i32;
        (w, h)
    }
}
