use crate::input;
use std::collections::HashMap;

pub fn solve() -> (Option<usize>, Option<usize>) {
    let input = input::DAY_2_INPUT;

    // Here are a few more examples:
    // A robot with program roygbv would travel a total distance of 11.
    // A robot with program vbgyor would travel a total distance of 30.
    // A robot with program vvvvvv would travel a total distance of 35.

    // landscape is "roygbv" repeated
    const LANDSCAPE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    const LANDSCAPE_REPEAT: usize = LANDSCAPE.len();

    let mut instruction_count = HashMap::new();
    let mut current_position = 0;

    for target in input.chars() {
        if !LANDSCAPE.contains(&target) {
            break;
        }

        // Count how many times we saw this instruction, for part 2
        if let Some(current) = instruction_count.get(&target) {
            instruction_count.insert(target, current + 1);
        } else {
            instruction_count.insert(target, 1);
        }

        // Move the robot (part 1)
        let mut on_target = false;
        while !on_target {
            current_position += 1;
            if target == LANDSCAPE[current_position % LANDSCAPE_REPEAT] {
                on_target = true;
            }
        }
    }

    // Part 2: Farthest is just the same as the previous step (we're starting
    // with r) then go -1 in the LANDSCAPE that will force the len() - step
    let mut highest_distance = 0;
    let mut current_instruction: usize = 0;
    let mut penalty = 0;
    let mut current = LANDSCAPE[current_instruction % LANDSCAPE_REPEAT];
    highest_distance += 6 * instruction_count.get(&current).unwrap_or(&0);

    loop {
        // Step
        if current_instruction == 0 {
            current_instruction = LANDSCAPE_REPEAT - 1
        } else {
            current_instruction -= 1;
        }
        penalty += 1;

        current = LANDSCAPE[current_instruction % LANDSCAPE_REPEAT];
        if current == 'r' {
            // We went around.
            break;
        }

        let count = instruction_count.get(&current).unwrap_or(&0);
        if *count != 0 {
            highest_distance += 6 * instruction_count.get(&current).unwrap_or(&0) - penalty;
            penalty = 0;
        }
    }

    (Some(current_position), Some(highest_distance))
}
