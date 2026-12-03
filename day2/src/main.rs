// Sequence: roygbv roygbv ...
// Consider this as a circular list
//
// The max distance between letters is 6.
// `r` to `r` -> 6
// `o` to `r` -> 5
// `g` to `v` -> 2
//
// Algorithm:
//     Base case -> next_char == current_char
//         total_distance += 6
//     Other
//         total_distance += (x - x0) % 6

use std::fs;

fn main() {
    // let input: Vec<char> = read_input("input.txt");

    // let total_distance = calculate_distance(input);
    let total_distance = second_part("src/input.txt");
    println!("Total distance: {total_distance}");
}

fn second_part(filename: &str) -> u16 {
    let input: Vec<char> = read_input(filename);
    let input = rearrange_input(input);
    calculate_distance(input)
}

fn read_input(input: &str) -> Vec<char> {
    fs::read_to_string(input).unwrap().chars().collect()
}

fn calculate_distance(input: Vec<char>) -> u16 {
    let waypoints_seq = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut current_pos: usize = 0; // initial position in "r"
    let mut total_distance: u16 = 0;
    for ch in input {
        if let Some(next_pos) = waypoints_seq.iter().position(|v| v == &ch) {
            if ch == waypoints_seq[current_pos] {
                total_distance += 6;
            } else {
                total_distance += ((next_pos as i8 - current_pos as i8).rem_euclid(6)) as u16;
            }
            current_pos = next_pos;
        }
    }
    return total_distance;
}

fn rearrange_input(input: Vec<char>) -> Vec<char> {
    let mut rearranged_input = input.clone();
    rearranged_input.sort_by_key(|&k| std::cmp::Reverse(char_weights(k)));
    return rearranged_input;
}

fn char_weights(c: char) -> u8 {
    match c {
        'r' => 6,
        'v' => 5,
        'b' => 4,
        'g' => 3,
        'y' => 2,
        'o' => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_1() {
        assert_eq!(
            calculate_distance(read_input("src/tests_files/part_one/input1.txt")),
            11
        );
    }

    #[test]
    fn part1_2() {
        assert_eq!(
            calculate_distance(read_input("src/tests_files/part_one/input2.txt")),
            30
        );
    }

    #[test]
    fn part1_3() {
        assert_eq!(
            calculate_distance(read_input("src/tests_files/part_one/input3.txt")),
            35
        );
    }

    #[test]
    fn part1_4() {
        assert_eq!(
            calculate_distance(read_input("src/tests_files/part_one/input4.txt")),
            61
        );
    }

    #[test]
    fn part1_5() {
        assert_eq!(
            calculate_distance(read_input("src/tests_files/part_one/input5.txt")),
            17
        );
    }

    #[test]
    fn part2_1() {
        assert_eq!(second_part("src/tests_files/part_two/input1.txt"), 33);
    }

    #[test]
    fn part2_2() {
        assert_eq!(second_part("src/tests_files/part_two/input2.txt"), 55);
    }

    #[test]
    fn part2_3() {
        assert_eq!(second_part("src/tests_files/part_two/input3.txt"), 103);
    }
}
