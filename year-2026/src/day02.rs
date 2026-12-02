#[aoc::register(2, "Part 1")]
pub fn part1(input: &str) -> usize {
    let mut distance = 0;

    for color in input.trim().chars() {
        let next = get_position(color);
        let current = distance % 6;

        distance += if next > current {
            next - current
        } else {
            6 + next - current
        }
    }

    distance

}

#[aoc::register(2, "Part 2")]
pub fn part2(input: &str) -> usize {
    let counts = input.trim()
        .chars()
        .fold([0; 6], |mut acc, color| {
            let next = get_position(color);
            acc[next] += 1;
            acc
        });

    let instruction_count = counts.iter().sum::<usize>();
    let instruction_switch_loss = counts[1..]
        .iter()
        .skip_while(|&&count| count == 0)
        .count();

    let distance = instruction_count * 6 - instruction_switch_loss;

    distance
}

fn get_position(color: char) -> usize {
    let next: usize = match &color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color {}", color)
    };
    next
}

