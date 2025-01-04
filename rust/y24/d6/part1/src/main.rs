extern crate d6;

use d6::map::Map;

fn main() {
    let input = include_str!("./input1.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> i32 {
    let mut map = Map::from(input);
    let mut guard = map.find_guard();
    let objects = map.find_objects();

    while map.guard_in_map(guard.pos()) {
        let guard_pos = guard.pos();
        map.set(guard_pos, 'x');

        let next_pos = guard.next_pos().to_array();
        if objects.contains(&next_pos) {
            guard.rotate();
        } else {
            guard.walk();
        }
    }

    map.get_xs()
}
