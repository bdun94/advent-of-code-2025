pub mod file {
    use std::fs::File;
    use std::io::{BufRead, BufReader, Error, ErrorKind, Lines, Result};
    use std::path::Path;

    pub fn read_file_and_get_lines<P>(filename: P) -> Result<Lines<BufReader<File>>>
    where
        P: AsRef<Path>,
    {
        let file = File::open(filename)?;
        Ok(BufReader::new(file).lines())
    }

    pub fn read_one_line(file_name: &str) -> Result<String> {
        let mut lines = read_file_and_get_lines(file_name)?;

        match lines.next() {
            Some(line_res) => line_res, // Ok(line) -> Ok(Some(line)), Err(e) -> Err(e)
            None => Err(Error::new(ErrorKind::UnexpectedEof, "no line found")),
        }
    }
}

pub mod output {
    use std::fmt::Display;

    pub fn print_solution<T: Display>(day: i32, part: i32, potential_result: Result<T, &str>) {
        match potential_result {
            Ok(result) => {
                let message = format!("Solution to day {} part {} is {}", day, part, result);
                println!("{}", message);
            }
            Err(msg) => {
                println!("{}", msg)
            }
        }
    }
}
