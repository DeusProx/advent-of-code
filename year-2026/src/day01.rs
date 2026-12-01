#[aoc::register(1, "Part 1")]
pub fn part1(input: &str) -> usize {
    let mut counts: Vec<_> = input.lines()
        .map(|line| line.parse::<usize>().unwrap())
        .fold([0; 1000], |mut acc, id| {
            acc[id] += 1;
            acc
        })
        .into_iter().enumerate()
        .filter(|&(_id, count)| count > 0)
        .collect();

    counts.sort_unstable_by_key(|&(_id, count)| 0 - count);

    counts
        .into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product::<usize>()
}

#[aoc::register(1, "Part 2")]
pub fn part2(input: &str) -> usize {
    let mut counts: Vec<_> = input.lines()
        .map(|line| line.parse::<usize>().unwrap())
        .fold([0; 1000], |mut acc, id| {
            acc[id] += 1;
            acc
        })
        .into_iter().enumerate()
        .filter(|&(_id, count)| count > 0)
        .collect();

    counts.sort_unstable_by_key(|&(_id, count)| count);

    counts
        .into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product::<usize>()
}

