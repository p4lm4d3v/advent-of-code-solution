extern crate d6;
extern crate glam;

use d6::{direction, guard};
use direction::Direction;
use glam::IVec2;
use guard::Guard;

#[test]
fn guard_next_pos1() {
    let guard = Guard::new(0, 0, Direction::Up);
    let result = guard.next_pos();
    let expected = IVec2::new(0, -1);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos2() {
    let guard = Guard::new(0, 0, Direction::Down);
    let result = guard.next_pos();
    let expected = IVec2::new(0, 1);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos3() {
    let guard = Guard::new(0, 0, Direction::Right);
    let result = guard.next_pos();
    let expected = IVec2::new(1, 0);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos4() {
    let guard = Guard::new(0, 0, Direction::Left);
    let result = guard.next_pos();
    let expected = IVec2::new(-1, 0);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos5() {
    let guard = Guard::new(0, 0, Direction::None);
    let result = guard.next_pos();
    let expected = IVec2::new(0, 0);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos6() {
    let guard = Guard::new(5, 5, Direction::Up);
    let result = guard.next_pos();
    let expected = IVec2::new(5, 4);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos7() {
    let guard = Guard::new(5, 5, Direction::Down);
    let result = guard.next_pos();
    let expected = IVec2::new(5, 6);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos8() {
    let guard = Guard::new(5, 5, Direction::Right);
    let result = guard.next_pos();
    let expected = IVec2::new(6, 5);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos9() {
    let guard = Guard::new(5, 5, Direction::Left);
    let result = guard.next_pos();
    let expected = IVec2::new(4, 5);
    assert_eq!(result, expected);
}

#[test]
fn guard_next_pos10() {
    let guard = Guard::new(5, 5, Direction::None);
    let result = guard.next_pos();
    let expected = IVec2::new(5, 5);
    assert_eq!(result, expected);
}
