use crate::utils::file::read_file_and_get_lines;

pub trait DialBehavior {
    fn left(&mut self, num: i32) -> ();
    fn right(&mut self, num: i32) -> ();
    fn solution(&mut self) -> u32;
}

#[derive(Default, Debug)]
struct DialPartOne {
    pub position: i32,
    pub solution: u32,
}

impl DialPartOne {
    const MAX: u32 = 99;
    fn default() -> Self {
        DialPartOne {
            position: 50,
            solution: 0,
        }
    }

    fn truncate(number: i32) -> i32 {
        number % 100
    }

    fn validate_solution(num: i32) -> bool {
        num == 0
    }

    fn check_solution_and_update(&mut self, num: i32) {
        if Self::validate_solution(num) {
            self.solution += 1;
        }
        self.position = num;
    }

    fn get_left_position(current_position: i32, new_position: i32) -> i32 {
        let diff: i32 = current_position - new_position;
        if diff < 0 {
            DialPartOne::MAX as i32 + 1 + diff // +1 to account for 0 indexing, -1 would be position 99
        } else {
            diff
        }
    }

    fn get_right_position(current_position: i32, new_position: i32) -> i32 {
        let diff = current_position + new_position;
        if diff > DialPartOne::MAX as i32 {
            diff - DialPartOne::MAX as i32 - 1 // -1 to account for 0 indexing, +1 would be position 0
        } else {
            diff
        }
    }
}

impl DialBehavior for DialPartOne {
    fn left(&mut self, number: i32) {
        let remainder = Self::truncate(number);

        let result = Self::get_left_position(self.position, remainder);
        self.check_solution_and_update(result);
    }

    fn right(&mut self, number: i32) {
        let remainder = Self::truncate(number);

        let result: i32 = Self::get_right_position(self.position, remainder);
        self.check_solution_and_update(result)
    }

    fn solution(&mut self) -> u32 {
        self.solution
    }
}

#[derive(Default, Debug)]
struct DialPartTwo {
    pub position: i32,
    pub solution: u32,
}

impl DialPartTwo {
    const MAX: u32 = 99;
    fn default() -> Self {
        DialPartTwo {
            position: 50,
            solution: 0,
        }
    }

    fn truncate(number: i32) -> (i32, u32) {
        let full_turns = number / 100;
        (number % 100, full_turns as u32)
    }

    fn get_left_position(current_position: i32, new_position: i32) -> (i32, u32) {
        let diff: i32 = current_position - new_position;
        if diff < 0 {
            // +1 to account for 0 indexing, -1 would be position 99
            // returning 1 as a second value to indicate that 0 was passed
            (
                DialPartTwo::MAX as i32 + 1 + diff,
                if current_position == 0 { 0 } else { 1 },
            )
        } else {
            // Check if it spins to 0, this is an edge case
            (diff, if diff == 0 { 1 } else { 0 })
        }
    }

    fn get_right_position(current_position: i32, new_position: i32) -> (i32, u32) {
        let diff = current_position + new_position;
        if diff > DialPartTwo::MAX as i32 {
            // -1 to account for 0 indexing, +1 would be position 0
            let new_value = diff - DialPartTwo::MAX as i32 - 1;

            // Going right past the max will always pass 0
            (new_value, 1)
        } else {
            (diff, 0)
        }
    }
}

impl DialBehavior for DialPartTwo {
    fn left(&mut self, number: i32) {
        let (remainder, full_turns) = Self::truncate(number);

        let (new_position, solutions) = Self::get_left_position(self.position, remainder);
        self.solution += full_turns + solutions;
        self.position = new_position
    }

    fn right(&mut self, number: i32) {
        let (remainder, full_turns) = Self::truncate(number);

        let (new_position, solutions) = Self::get_right_position(self.position, remainder);
        self.solution += full_turns + solutions;
        self.position = new_position;
    }

    fn solution(&mut self) -> u32 {
        self.solution
    }
}

fn dial_runner(dial: &mut impl DialBehavior, line: &str) {
    let mut chars = line.chars();
    let command = chars.next().unwrap();
    let number = chars.as_str().parse::<i32>().unwrap();

    match command {
        'L' => dial.left(number),
        'R' => dial.right(number),
        _ => panic!("Invalid command: {}", command),
    }
}
pub fn solution_part_one(file_name: &str) {
    if let Ok(lines) = read_file_and_get_lines(file_name) {
        let mut dial = DialPartOne::default();
        for line_result in lines {
            dial_runner(&mut dial, line_result.unwrap().as_str());
        }

        println!("{}", dial.solution())
    }
}

pub fn solution_part_two(file_name: &str) {
    if let Ok(lines) = read_file_and_get_lines(file_name) {
        let mut dial = DialPartTwo::default();
        for line_result in lines {
            dial_runner(&mut dial, line_result.unwrap().as_str());
        }

        println!("{}", dial.solution())
    }
}
