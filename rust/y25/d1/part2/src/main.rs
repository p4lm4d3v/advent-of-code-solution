extern crate d1;

fn main() {
    let input = include_str!("./input2.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> i32 {
    let lines = input.lines().collect::<Vec<_>>();

    let mut pos = 50;
    let mut vals = vec![-1];

    for line in lines {
        let op: d1::Op = d1::parse_line(line);

        match op {
            d1::Op::Add(v) => {
                let a = pos;
                let b = pos + v;

                for i in a..=b {
                    let x = i % 100;
                    if x != vals.last().cloned().unwrap() {
                      vals.push(x);
                    }
                }
            },
            d1::Op::Sub(v) => {
              let a = pos - v;
              let b = pos;
              for i in (a..=b).rev() {
                let x = (i + 100) % 100;
                if x != vals.last().cloned().unwrap() {
                  vals.push(x);
                }
              }
            },
            d1::Op::Noop => {
                vals.push(pos);
            }
        }

        pos = vals.last().cloned().unwrap();
    }

    vals.iter().filter(|&&x| x == 0).count() as i32
}


