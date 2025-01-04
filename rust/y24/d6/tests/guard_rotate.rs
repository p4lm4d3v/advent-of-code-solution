extern crate d6;
extern crate glam;

use d6::{direction, guard};
use direction::Direction;
use guard::Guard;

#[test]
fn guard_rotate1() {
    let mut guard = Guard::new(0, 0, Direction::Up);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Right);
}

#[test]
fn guard_rotate2() {
    let mut guard = Guard::new(0, 0, Direction::Right);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Down);
}

#[test]
fn guard_rotate3() {
    let mut guard = Guard::new(0, 0, Direction::Down);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Left);
}

#[test]
fn guard_rotate4() {
    let mut guard = Guard::new(0, 0, Direction::Left);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Up);
}

#[test]
fn guard_rotate5() {
    let mut guard = Guard::new(0, 0, Direction::None);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::None);
}

#[test]
fn guard_rotate6() {
    let mut guard = Guard::new(0, 0, Direction::Up);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Right);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Down);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Left);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Up);
}

#[test]
fn guard_rotate7() {
    let mut guard = Guard::new(5, 5, Direction::Up);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Right);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Down);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Left);
    guard.rotate();
    assert_eq!(guard.dir(), &Direction::Up);
}

#[test]
fn guard_rotate8() {
    let mut guard = Guard::new(0, 0, Direction::Up);
    for _ in 0..4 {
        guard.rotate();
    }
    assert_eq!(guard.dir(), &Direction::Up);
}

#[test]
fn guard_rotate9() {
    let mut guard = Guard::new(0, 0, Direction::Right);
    for _ in 0..4 {
        guard.rotate();
    }
    assert_eq!(guard.dir(), &Direction::Right);
}

#[test]
fn guard_rotate10() {
    let mut guard = Guard::new(0, 0, Direction::Down);
    for _ in 0..4 {
        guard.rotate();
    }
    assert_eq!(guard.dir(), &Direction::Down);
}

#[test]
fn guard_rotate11() {
    let mut guard = Guard::new(0, 0, Direction::Left);
    for _ in 0..4 {
        guard.rotate();
    }
    assert_eq!(guard.dir(), &Direction::Left);
}
