#[derive(Debug, PartialEq, Eq)]
pub enum Op {
  Add(i32),
  Sub(i32),
  Noop,
}

impl Op {
  pub fn apply(&self, pos: &mut i32) {
    *pos = match self {
        Op::Add(val) =>  (*pos + *val) % 100,
          Op::Sub(val) => (*pos - *val + 100) % 100,
          Op::Noop => {*pos},
      }
  }
}


pub fn parse_line(line: &str) -> Op {
  let line = line.trim();
  let op_char: char = line.chars().next().unwrap();
  let op_num: i32 = line[1..].trim().parse().unwrap();

  if op_char == 'R' {
      return Op::Add(op_num);
  } else if op_char == 'L' {
      return Op::Sub(op_num);
  }

  Op::Noop
}
