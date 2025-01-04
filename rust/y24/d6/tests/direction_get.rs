extern crate d6;
extern crate glam;

use d6::direction::Direction;
use glam::IVec2;

#[test]
fn direction_get1() {
    let expected = IVec2::new(0, -1);
    let result = Direction::Up.get();
    assert_eq!(result, expected);
}

#[test]
fn direction_get2() {
    let expected = IVec2::new(0, 1);
    let result = Direction::Down.get();
    assert_eq!(result, expected);
}

#[test]
fn direction_get3() {
    let expected = IVec2::new(1, 0);
    let result = Direction::Right.get();
    assert_eq!(result, expected);
}

#[test]
fn direction_get4() {
    let expected = IVec2::new(-1, 0);
    let result = Direction::Left.get();
    assert_eq!(result, expected);
}

#[test]
fn direction_get5() {
    let expected = IVec2::new(0, 0);
    let result = Direction::None.get();
    assert_eq!(result, expected);
}
