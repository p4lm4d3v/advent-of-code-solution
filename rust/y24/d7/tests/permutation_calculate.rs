extern crate d7;

use d7::{equation, operation, permutation};

use equation::Equation;
use operation::Operation;
use permutation::Permutation;

#[test]
fn permutation_calculate1() {
    let sources = vec![10, 19];
    let equation = Equation::new(29, sources);
    let ops = vec![Operation::Add];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 29);
}
#[test]
fn permutation_calculate2() {
    let sources = vec![10, 19];
    let equation = Equation::new(190, sources);
    let ops = vec![Operation::Mul];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 190);
}
#[test]
fn permutation_calculate3() {
    let sources = vec![81, 40, 27];
    let equation = Equation::new(148, sources);
    let ops = vec![Operation::Add, Operation::Add];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 148);
}
#[test]
fn permutation_calculate4() {
    let sources = vec![81, 40, 27];
    let equation = Equation::new(87480, sources);
    let ops = vec![Operation::Mul, Operation::Mul];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 87480);
}
#[test]
fn permutation_calculate5() {
    let sources = vec![81, 40, 27];
    let equation = Equation::new(3267, sources);
    let ops = vec![Operation::Add, Operation::Mul];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 3267);
}
#[test]
fn permutation_calculate6() {
    let sources = vec![81, 40, 27];
    let equation = Equation::new(3267, sources);
    let ops = vec![Operation::Mul, Operation::Add];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 3267);
}
#[test]
fn permutation_calculate7() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(53, sources);
    let ops = vec![Operation::Add, Operation::Add, Operation::Add];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 53);
}
#[test]
fn permutation_calculate8() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(660, sources);
    let ops = vec![Operation::Add, Operation::Add, Operation::Mul];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 660);
}
#[test]
fn permutation_calculate9() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(292, sources);
    let ops = vec![Operation::Add, Operation::Mul, Operation::Add];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 292);
}
#[test]
fn permutation_calculate10() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(5440, sources);
    let ops = vec![Operation::Add, Operation::Mul, Operation::Mul];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 5440);
}
#[test]
fn permutation_calculate11() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(102, sources);
    let ops = vec![Operation::Mul, Operation::Add, Operation::Add];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 102);
}
#[test]
fn permutation_calculate12() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(1640, sources);
    let ops = vec![Operation::Mul, Operation::Add, Operation::Mul];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 1640);
}
#[test]
fn permutation_calculate13() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(1076, sources);
    let ops = vec![Operation::Mul, Operation::Mul, Operation::Add];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 1076);
}
#[test]
fn permutation_calculate14() {
    let sources = vec![11, 6, 16, 20];
    let equation = Equation::new(21120, sources);
    let ops = vec![Operation::Mul, Operation::Mul, Operation::Mul];
    let permut = Permutation::new(equation, ops);
    assert_eq!(permut.calculate(), 21120);
}
