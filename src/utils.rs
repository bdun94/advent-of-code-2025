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

    pub fn read_and_get_lines_as_vector(file_name: &str) -> Result<Vec<String>> {
        let lines = read_file_and_get_lines(file_name)?;
        lines.collect()
    }

    pub fn aggregate_lines<T, F>(file_name: &str, reducer: F, init: T) -> Result<T>
    where
        F: Fn(T, &str) -> T,
    {
        let lines = read_file_and_get_lines(file_name)?;

        let value = lines.into_iter().try_fold(init, |acc: T, cur| {
            let line = cur?;
            Ok::<T, Error>(reducer(acc, &line))
        })?;

        Ok(value)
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
