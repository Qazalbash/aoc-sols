mod input;
use std::collections::HashMap;

fn count_collect_sort(input: Vec<u32>) -> Vec<(u32, u32)> {
    let counter = input.iter().fold(HashMap::new(), |mut map, &item| {
        *map.entry(item).or_insert(0_u32) += 1_u32;
        map
    });

    let mut collection: Vec<(u32, u32)> = counter.into_iter().collect();
    collection.sort_by_key(|a| a.1);
    collection
}

pub mod part1 {

    use crate::count_collect_sort;

    pub fn solve(input: Vec<u32>) -> u32 {
        let collection = count_collect_sort(input);
        let n = collection.len();
        collection[n - 1].0 * collection[n - 2].0 * collection[n - 3].0
    }
}

pub mod part2 {
    use crate::count_collect_sort;

    pub fn solve(input: Vec<u32>) -> u32 {
        let collection = count_collect_sort(input);
        collection[0].0 * collection[1].0 * collection[2].0
    }
}

#[cfg(test)]
mod tests {
    use super::{input, part1, part2};

    #[test]
    fn sample_test1() {
        let result = part1::solve(input::sample_case());
        assert_eq!(result, 186276 as u32);
    }

    #[test]
    fn test_part1() {
        let result = part1::solve(input::case());
        assert_eq!(result, 392977760 as u32);
    }

    #[test]
    fn sample_test2() {
        let result = part2::solve(input::sample_case());
        assert_eq!(result, 193050 as u32);
    }

    #[test]
    fn test_part2() {
        let result = part2::solve(input::case());
        assert_eq!(result, 93999312 as u32);
    }
}
