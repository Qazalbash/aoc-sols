mod input;

pub fn instuction_number(c: char) -> u32 {
    match c {
        'r' => 0_u32,
        'o' => 1_u32,
        'y' => 2_u32,
        'g' => 3_u32,
        'b' => 4_u32,
        'v' => 5_u32,
        _ => todo!(),
    }
}

pub mod part1 {
    use crate::instuction_number;

    pub fn solve(program: &str) -> u32 {
        let mut head: u32 = 0_u32;
        let mut distance: u32 = 0_u32;
        for c in program.chars() {
            let inst_no = instuction_number(c);
            if inst_no == head {
                distance += 6;
            } else {
                distance += (6 + inst_no - head) % 6;
                head = inst_no;
            }
        }
        distance
    }
}

pub mod part2 {
    use crate::instuction_number;

    fn total_count(counter: [u32; 6]) -> u32 {
        counter[0] + counter[1] + counter[2] + counter[3] + counter[4] + counter[5]
    }

    pub fn solve(program: &str) -> u32 {
        let mut counter: [u32; 6] = [0, 0, 0, 0, 0, 0];
        for c in program.chars() {
            let inst_no = instuction_number(c) as usize;
            counter[inst_no] += 1;
        }

        let mut head: u32 = 0_u32;
        let mut distance: u32 = 6 * counter[0];
        counter[0] = 0;

        loop {
            if total_count(counter) == 0 {
                break;
            }

            let mut max_dist: u32 = 0_u32;
            let mut new_head: u32 = 0_u32;

            for (inst_no, count) in counter.iter().enumerate() {
                if (*count == 0) || (inst_no as u32 == head) {
                    continue;
                }

                let new_dist: u32 = (6 + (inst_no as u32) - head) % 6;

                if max_dist < new_dist {
                    max_dist = new_dist;
                    new_head = inst_no as u32;
                }
            }

            distance += max_dist + 6 * (counter[new_head as usize] - 1);
            counter[new_head as usize] = 0;
            head = new_head;
        }
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::{input, part1, part2};

    #[test]
    fn sample_part_1_case_1() {
        let result = part1::solve(input::SAMPLE_PART_1_CASE_1);
        assert_eq!(result, 16);
    }

    #[test]
    fn sample_part_1_case_2() {
        let result = part1::solve(input::SAMPLE_PART_1_CASE_2);
        assert_eq!(result, 11);
    }

    #[test]
    fn sample_part_1_case_3() {
        let result = part1::solve(input::SAMPLE_PART_1_CASE_3);
        assert_eq!(result, 30);
    }

    #[test]
    fn sample_part_1_case_4() {
        let result = part1::solve(input::SAMPLE_PART_1_CASE_4);
        assert_eq!(result, 35);
    }

    #[test]
    fn part1() {
        let result = part1::solve(input::INPUT);
        assert_eq!(result, 3527);
    }

    #[test]
    fn sample_part_2_case_1() {
        let result = part2::solve(input::SAMPLE_PART_2_CASE_1);
        assert_eq!(result, 32);
    }

    #[test]
    fn sample_part_2_case_2() {
        let result = part2::solve(input::SAMPLE_PART_2_CASE_2);
        assert_eq!(result, 33);
    }

    #[test]
    fn sample_part_2_case_3() {
        let result = part2::solve(input::SAMPLE_PART_2_CASE_3);
        assert_eq!(result, 55);
    }

    #[test]
    fn sample_part_2_case_4() {
        let result = part2::solve(input::SAMPLE_PART_2_CASE_4);
        assert_eq!(result, 103);
    }

    #[test]
    fn part2() {
        let result = part2::solve(input::INPUT);
        assert_eq!(result, 5851);
    }
}
