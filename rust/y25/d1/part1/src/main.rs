
extern crate d1;

fn main() {
    let input = include_str!("./input1.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> i32 {
    let lines = input.lines().collect::<Vec<_>>();
    let mut arrow_pos = 50;
    let mut count_zero = 0;

    for line in lines {
        let op: d1::Op = d1::parse_line(line);
        op.apply(&mut arrow_pos);
        if arrow_pos == 0 {
          count_zero += 1;
        }
    }


    count_zero
}













