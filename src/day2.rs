use aoc_runner_derive::aoc;
use eyre::Result;

struct Pattern {
    pat: [char; 12],
    pos: usize,
}

impl Pattern {
    const PATTERN: &str = "roygbvroygbv";

    fn new() -> Self {
        Pattern {
            pat: Self::PATTERN.chars().collect::<Vec<_>>().try_into().unwrap(),
            pos: 0,
        }
    }

    fn distance(&self, first: char, other: char) -> usize {
        if first == other {
            return 6;
        }
        let from = self.pos(first);
        let dist = self.pat
            .into_iter()
            .skip(from + 1)
            .inspect(|&c| println!("{c}"))
            .position(|c| c == other)
            .unwrap()
            + 1;
        dist
    }

    #[inline]
    fn pos(&self, ch: char) -> usize {
        match ch {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid character"),
        }
    }

    fn step(&mut self, ch: char) -> usize {
        let old = self.pos(ch);
        let dist = self.distance(self.pat[old], ch);
        self.pos = (old + dist) % 6;
        dist
    }

    fn run(&mut self, program: &str) -> usize {
        let res = program.chars().fold(0, |acc, c| {
            //let dist = self.step(c);
            let old = self.pos;
            let dist = self.distance(self.pat[old], c);
            self.pos = (old + dist) % 6;
            acc + dist
        });
        res
    }

    fn compile(&mut self, program: &str) -> String {
        let mut opt = program.chars().map(|c| {
            let old = self.pos;
            let dist = self.distance(self.pat[old], c);
            (c, dist)
        }).collect::<Vec<(char, usize)>>();
        dbg!(&opt);
        opt.sort_by(|a, b| b.1.cmp(&a.1));
        opt.iter().map(|(c, _)| *c).collect()
    }
}


// -----

#[aoc(day2, part1)]
fn solve_part1(input: &str) -> Result<usize> {
    let mut p = Pattern::new();
    Ok(p.run(input))
}

#[aoc(day2, part2)]
fn solve_part2(_input: &str) -> Result<usize> {
    let mut p = Pattern::new();
    let opt = p.compile(_input);
    Ok(p.run(&opt))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case('r', 0)]
    #[case('o', 1)]
    #[case('y', 2)]
    #[case('g', 3)]
    #[case('b', 4)]
    #[case('v', 5)]
    fn test_pattern_pos(#[case] ch: char, #[case] res: usize) {
        let pattern = Pattern::new();
        assert_eq!(pattern.pos(ch), res);
    }

    #[rstest]
    #[case('r', 'r', 6)]
    #[case('r', 'o', 1)]
    #[case('r', 'y', 2)]
    #[case('r', 'g', 3)]
    #[case('r', 'b', 4)]
    #[case('r', 'v', 5)]
    #[case('v', 'r', 1)]
    #[case('v', 'v', 6)]
    fn test_pattern_distance(#[case] first: char, #[case] second: char, #[case] res: usize) {
        let pattern = Pattern::new();
        assert_eq!(pattern.distance(first, second), res);
    }

    #[rstest]
    #[case("rybryb", 16)]
    #[case("vrvbvg", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_pattern_run_part1(#[case] program: &str, #[case] res: usize) {
        let mut pattern = Pattern::new();
        assert_eq!(pattern.run(program), res);
    }

    #[rstest]
    #[case("rybryb", "rrbbyy")]
    #[case("vrvbvg", "rvvvbg")]
    fn test_compile(#[case] program: &str, #[case] opt: &str) {
        let mut pattern = Pattern::new();
        assert_eq!(pattern.compile(program), opt);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_pattern_run_part2(#[case] program: &str, #[case] res: usize) {
        let mut pattern = Pattern::new();

        let opt = pattern.compile(program);
        eprintln!("{}", &opt);
        assert_eq!(pattern.run(&opt), res);
    }
}
