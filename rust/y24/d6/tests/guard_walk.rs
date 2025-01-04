extern crate d6;
extern crate glam;

use d6::{direction, guard};
use direction::Direction;
use glam::IVec2;
use guard::Guard;

#[test]
fn guard_walk1() {
    let mut guard = Guard::new(0, 0, Direction::Up);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(0, -1));
}

#[test]
fn guard_walk2() {
    let mut guard = Guard::new(0, 0, Direction::Down);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(0, 1));
}

#[test]
fn guard_walk3() {
    let mut guard = Guard::new(0, 0, Direction::Right);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(1, 0));
}

#[test]
fn guard_walk4() {
    let mut guard = Guard::new(0, 0, Direction::Left);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(-1, 0));
}

#[test]
fn guard_walk5() {
    let mut guard = Guard::new(0, 0, Direction::None);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(0, 0));
}

#[test]
fn guard_walk6() {
    let mut guard = Guard::new(5, 5, Direction::Up);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(5, 4));
}

#[test]
fn guard_walk7() {
    let mut guard = Guard::new(5, 5, Direction::Down);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(5, 6));
}

#[test]
fn guard_walk8() {
    let mut guard = Guard::new(5, 5, Direction::Right);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(6, 5));
}

#[test]
fn guard_walk9() {
    let mut guard = Guard::new(5, 5, Direction::Left);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(4, 5));
}

#[test]
fn guard_walk10() {
    let mut guard = Guard::new(5, 5, Direction::None);
    guard.walk();
    assert_eq!(guard.pos(), IVec2::new(5, 5));
}

#[test]
fn guard_walk11() {
    let mut guard = Guard::new(0, 0, Direction::Up);
    for _ in 0..3 {
        guard.walk();
    }
    assert_eq!(guard.pos(), IVec2::new(0, -3));
}

#[test]
fn guard_walk12() {
    let mut guard = Guard::new(0, 0, Direction::Up);
    for _ in 0..4 {
        guard.walk();
        guard.rotate();
    }
    assert_eq!(guard.pos(), IVec2::new(0, 0));
}
