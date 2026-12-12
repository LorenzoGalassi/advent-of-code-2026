use std::fs;

fn distance(from: usize, to: usize) -> usize {
    if from < to {
        to - from
    } else if from == to {
        6
    } else {
        6 - (from - to)
    }
}

fn main() {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];

    let content = fs::read_to_string("./input.txt").expect("Unable to read file");
    let program = content.trim();

    // PART 1

    let mut current_index: usize = 0;
    let mut total: usize = 0;

    for letter in program.chars() {
        let target_index = colors
            .iter()
            .position(|&c| c == letter)
            .expect("Unknown color in program");

        let step = distance(current_index, target_index);
        total += step;

        current_index = target_index;
    }

    println!("Total distance: {}", total);

    // PART 2

    // PART 2

    let mut counts = [0usize; 6];

    for letter in program.chars() {
        let index = colors
            .iter()
            .position(|&c| c == letter)
            .expect("Unknown color in program");

        counts[index] += 1;
    }

    let mut rearranged: Vec<char> = Vec::new();
    let mut current_index: usize = 0;

    loop {
        let mut best_index: Option<usize> = None;
        let mut best_distance: usize = 0;

        for index in 0..colors.len() {
            if counts[index] == 0 {
                continue;
            }

            let d = distance(current_index, index);
            if d > best_distance {
                best_distance = d;
                best_index = Some(index);
            }
        }

        match best_index {
            None => break,
            Some(index) => {
                for _ in 0..counts[index] {
                    rearranged.push(colors[index]);
                }

                counts[index] = 0;
                current_index = index;
            }
        }
    }

    let mut current_index: usize = 0;
    let mut total: usize = 0;

    for letter in rearranged {
        let target_index = colors
            .iter()
            .position(|&c| c == letter)
            .expect("Unknown color in program");

        let step = distance(current_index, target_index);
        total += step;

        current_index = target_index;
    }

    println!("Part 2 total distance: {}", total);
}
