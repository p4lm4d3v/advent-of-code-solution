use equation::Equation;
use operation::Operation;

#[derive(Debug)]
pub struct Permutation {
    pub equation: Equation,
    ops: Vec<Operation>,
}

impl Permutation {
    pub fn new(equation: Equation, ops: Vec<Operation>) -> Self {
        Self { equation, ops }
    }

    pub fn valid(&self) -> bool {
        self.calculate() == self.equation.target()
    }

    fn ops(&self) -> Vec<Operation> {
        self.ops.clone()
    }

    pub fn calculate(&self) -> i128 {
        let mut sources = self.equation.sources();
        let mut ops = self.ops();

        sources.reverse();
        ops.reverse();

        while sources.len() > 1 {
            let a = sources.pop().unwrap();
            let b = sources.pop().unwrap();
            let operation = ops.pop().unwrap();

            let result = operation.calculate(a, b);
            sources.push(result);
        }

        sources[0]
    }
}
