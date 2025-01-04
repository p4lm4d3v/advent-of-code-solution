extern crate d7;

use d7::{equation, parser};
use std::{collections, iter};

use collections::HashSet;
use equation::Equation;
use iter::FromIterator;
use parser::Parser;

#[test]
fn parser_parse1() {
    let input = "190: 10 19";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(190, vec![10, 19])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse2() {
    let input = "3267: 81 40 27";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(3267, vec![81, 40, 27])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse3() {
    let input = "83: 17 5";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(83, vec![17, 5])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse4() {
    let input = "156: 15 6";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(156, vec![15, 6])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse5() {
    let input = "7290: 6 8 6 15";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(7290, vec![6, 8, 6, 15])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse6() {
    let input = "161011: 16 10 13";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(161011, vec![16, 10, 13])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse7() {
    let input = "192: 17 8 14";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(192, vec![17, 8, 14])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse8() {
    let input = "21037: 9 7 18 13";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(21037, vec![9, 7, 18, 13])]);
    assert_eq!(result, expected);
}
#[test]
fn parser_parse9() {
    let input = "292: 11 6 16 20";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![Equation::new(292, vec![11, 6, 16, 20])]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse10() {
    let input = "190: 10 19\n3267: 81 40 27";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(190, vec![10, 19]),
        Equation::new(3267, vec![81, 40, 27]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse11() {
    let input = "190: 10 19\n83: 17 5";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(190, vec![10, 19]),
        Equation::new(83, vec![17, 5]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse12() {
    let input = "190: 10 19\n156: 15 6";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(190, vec![10, 19]),
        Equation::new(156, vec![15, 6]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse13() {
    let input = "3267: 81 40 27\n83: 17 5";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(3267, vec![81, 40, 27]),
        Equation::new(83, vec![17, 5]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse14() {
    let input = "3267: 81 40 27\n156: 15 6";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(3267, vec![81, 40, 27]),
        Equation::new(156, vec![15, 6]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse15() {
    let input = "83: 17 5\n156: 15 6";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(83, vec![17, 5]),
        Equation::new(156, vec![15, 6]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse16() {
    let input = "156: 15 6\n7290: 6 8 6 15";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(156, vec![15, 6]),
        Equation::new(7290, vec![6, 8, 6, 15]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse17() {
    let input = "7290: 6 8 6 15\n161011: 16 10 13";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(7290, vec![6, 8, 6, 15]),
        Equation::new(161011, vec![16, 10, 13]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse18() {
    let input = "161011: 16 10 13\n192: 17 8 14";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(161011, vec![16, 10, 13]),
        Equation::new(192, vec![17, 8, 14]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse19() {
    let input = "192: 17 8 14\n21037: 9 7 18 13";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(192, vec![17, 8, 14]),
        Equation::new(21037, vec![9, 7, 18, 13]),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn parser_parse20() {
    let input = "190: 10 19\n3267: 81 40 27\n83: 17 5";
    let result = Parser::parse(input);
    let expected = HashSet::from_iter(vec![
        Equation::new(190, vec![10, 19]),
        Equation::new(3267, vec![81, 40, 27]),
        Equation::new(83, vec![17, 5]),
    ]);
    assert_eq!(result, expected);
}
