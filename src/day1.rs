use std::collections::HashMap;
use aoc_runner_derive::{aoc, aoc_generator};
use eyre::Result;

// -----

#[aoc(day1, part1)]
fn solve_part1(input: &str) -> Result<usize> {
    let mut all = HashMap::<usize, usize>::new();
    input
        .lines()
        .for_each(|l| {
            let l = l.parse::<usize>().unwrap();
            let v = *all.get(&l).unwrap_or(&0usize) + 1;
            all.insert(l, v);
        });
    let mut keys = all.keys().collect::<Vec<_>>();
    keys.sort_by_key(|&k| all[k]);
    dbg!(&keys.reverse());
    let fin = keys[0] * keys[1] * keys[2];
    Ok(fin)
}

#[aoc(day1, part2)]
fn solve_part2(input: &str) -> Result<usize> {
    let mut all = HashMap::<usize, usize>::new();
    input
        .lines()
        .for_each(|l| {
            let l = l.parse::<usize>().unwrap();
            let v = *all.get(&l).unwrap_or(&0usize) + 1;
            all.insert(l, v);
        });
    let mut keys = all.keys().collect::<Vec<_>>();
    keys.sort_by_key(|&k| all[k]);
    let fin = keys[0] * keys[1] * keys[2];
    Ok(fin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_day1_part1() {
        let s = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

        assert_eq!(solve_part1(s).unwrap(), 186276);
    }


}
