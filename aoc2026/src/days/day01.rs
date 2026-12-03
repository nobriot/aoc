use crate::input;
use std::collections::HashMap;

pub fn solve() -> (Option<usize>, Option<usize>) {
    let input = input::DAY_1_INPUT;

    let mut ids = HashMap::new();
    for line in input.lines() {
        let id: usize = line.parse().expect("valid input");
        if let Some(current) = ids.get(&id) {
            ids.insert(id, current + 1);
        } else {
            ids.insert(id, 1);
        }
    }

    let mut sorted_ids: Vec<(usize, usize)> = ids.iter().map(|(id, count)| (*id, *count)).collect();
    sorted_ids.sort_unstable_by_key(|a| a.1);

    let part1 = sorted_ids.iter().rev().take(3).map(|(id, _)| *id).product();
    let part2 = sorted_ids.iter().take(3).map(|(id, _)| *id).product();

    (Some(part1), Some(part2))
}
