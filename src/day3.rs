use aoc_runner_derive::{aoc, aoc_generator};
use eyre::Result;
use sprs::CsMat;

// -----

#[aoc_generator(day3)]
fn input_generator(input: &str) -> CsMat<u8> {
    let rows = input.lines().count();
    let cols = input.lines().next().map_or(0, str::len);

    let mut indptr = Vec::with_capacity(rows + 1);
    let mut indices = Vec::new();

    indptr.push(0);

    for line in input.lines() {
        assert_eq!(line.len(), cols, "Non-rectangular matrix");

        indices.extend(
            line.bytes()
                .enumerate()
                .filter_map(|(col, cell)| (cell == b'#').then_some(col)),
        );

        indptr.push(indices.len());
    }

    let data = vec![1u8; indices.len()];

    CsMat::new((rows, cols), indptr, indices, data)
}

#[aoc(day3, part1)]
fn solve_part1(mat: &CsMat<u8>) -> usize {
    let mut count = 0;

    for (row, values) in mat.outer_iterator().enumerate() {
        let cols = values.indices();

        for (i, &left) in cols.iter().enumerate() {
            for &right in &cols[i + 1..] {
                let side = right - left;
                let bottom = row + side;

                if bottom >= mat.rows() {
                    break;
                }

                if mat.get(bottom, left).is_some() && mat.get(bottom, right).is_some() {
                    count += 1;
                }
            }
        }
    }
    count as usize
}

// -----

type Point = (isize, isize);

fn contains(mat: &CsMat<u8>, (row, col): Point) -> bool {
    row >= 0
        && col >= 0
        && row < mat.rows() as isize
        && col < mat.cols() as isize
        && mat.get(row as usize, col as usize).is_some()
}

#[aoc(day3, part2)]
fn solve_part2(mat: &CsMat<u8>) -> usize {
    assert!(mat.is_csr());

    let mut count = 0;

    for (_, (r1, c1)) in mat.iter() {
        let a = (r1 as isize, c1 as isize);

        for (_, (r2, c2)) in mat.iter() {
            let b = (r2 as isize, c2 as isize);

            if b <= a {
                continue;
            }

            let dr = b.0 - a.0;
            let dc = b.1 - a.1;

            let c = (b.0 + dc, b.1 - dr);
            let d = (a.0 + dc, a.1 - dr);

            if c > a && d > a && contains(mat, c) && contains(mat, d) {
                count += 1;
            }
        }
    }
    count as usize
}

#[allow(dead_code)]
fn print_matrix_content(mat: &CsMat<u8>) {
    for (_, val) in mat.iter() {
        println!("row: {}, col: {}", val.0, val.1);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".....\n.....\n.....\n.....\n.....", 0)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#..#\n.##.\n.##.\n#..#", 2)]
    fn test_solve_day3_part1(#[case] input: &str, #[case] expected: usize) {
        let m = input_generator(input);
        assert_eq!(solve_part1(&m), expected);
    }

    #[rstest]
    // Single axis-aligned squares
    #[case("##\n##", 1)]
    #[case("#.#\n...\n#.#", 1)]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    // Single rotated squares
    #[case(".#.\n#.#\n.#.", 1)]
    #[case(".#...\n....#\n.....\n#....\n...#.", 1)]
    #[case("..#..\n.....\n#...#\n.....\n..#..", 1)]
    #[case("..#.\n#...\n...#\n.#..", 1)]
    // Multiple disjoint or overlapping squares
    #[case("##.##\n##.##", 2)]
    #[case("###\n#.#\n###", 2)]
    #[case("###\n###", 2)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 6)]
    // Dense square matrices
    #[case("##\n##", 1)]
    #[case("###\n###\n###", 6)]
    #[case("####\n####\n####\n####", 20)]
    #[case("#####\n#####\n#####\n#####\n#####", 50)]
    #[case("######\n######\n######\n######\n######\n######", 105)]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    fn test_solve_day3_part2(#[case] input: &str, #[case] expected: usize) {
        let m = input_generator(input);
        assert_eq!(solve_part2(&m), expected);
    }
}
