use std::fmt::Display;

pub struct ExResult<T: Display> where  {
    pub part1: T,
    pub part2: T,
}
