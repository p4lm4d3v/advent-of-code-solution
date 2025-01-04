use equation::Equation;
use operation::Operation;
use permutation::Permutation;

#[derive(Debug)]
pub struct Mutator<'a> {
    equation: &'a Equation,
}

impl<'a> Mutator<'a> {
    pub fn new(equation: &'a Equation) -> Self {
        Self { equation }
    }
    pub fn permutations(&self, ops: Vec<Operation>) -> Vec<Permutation> {
        let ops = &ops;
        let n = self.equation.sources().len() - 1;

        Self::combinations(ops, n)
            .iter()
            .map(|ops| {
                let equation = Equation::new(self.equation.target(), self.equation.sources());
                Permutation::new(equation, ops.clone())
            })
            .collect()
    }
    fn combinations(symbols: &[Operation], n: usize) -> Vec<Vec<Operation>> {
        if n == 0 {
            return vec![vec![]];
        }

        let mut result = Vec::new();
        for symbol in symbols {
            let sub_combinations = Self::combinations(symbols, n - 1);
            for mut sub_combination in sub_combinations {
                sub_combination.insert(0, symbol.clone());
                result.push(sub_combination);
            }
        }
        result
    }
}
