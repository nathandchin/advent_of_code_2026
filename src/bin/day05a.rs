use std::{
    collections::HashSet,
    io::{read_to_string, stdin},
};

use color_eyre::{Result, eyre::eyre};

fn main() -> Result<()> {
    let input = read_to_string(stdin())?;
    let res = solve(&input)?;
    println!("{}", res);
    Ok(())
}

fn do_op(op: &str, n: u32) -> Result<u32> {
    if op.starts_with('*') {
        Ok(n * op[1..].parse::<u32>()?)
    } else if op.starts_with('/') {
        Ok(n / op[1..].parse::<u32>()?)
    } else if let Ok(d) = op.parse::<u32>() {
        Ok(n * 10 + d)
    } else if op.chars().nth(1).unwrap() == '-' {
        let (a, b) = op.split_once("->").ok_or(eyre!("split"))?;
        Ok(format!("{n}").replace(a, b).parse::<u32>()?)
    } else if op.starts_with('o') {
        Ok(format!("{n:o}").parse::<u32>()?)
    } else {
        if n < 10 { Ok(0) } else { Ok(n / 10) }
    }
}

fn solve(input: &str) -> Result<u32> {
    let input = input.trim().replace("[", "").replace("]", "");
    let ops: Vec<_> = input.split(' ').collect();

    let mut seen = HashSet::new();

    for op1 in ops.iter() {
        for op2 in ops.iter() {
            for op3 in ops.iter() {
                let mut curr = 0;
                curr = do_op(op1, curr)?;
                curr = do_op(op2, curr)?;
                curr = do_op(op3, curr)?;
                seen.insert(curr);
            }
        }
    }

    Ok(seen.iter().fold(0, |acc, n| acc + n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() -> Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve(input)?, 4268);
        Ok(())
    }

    #[test]
    fn test_oct() -> Result<()> {
        assert_eq!(do_op("oct", 173)?, 255);
        Ok(())
    }

    #[test]
    fn test_bksp() -> Result<()> {
        assert_eq!(do_op("bksp", 26)?, 2);
        assert_eq!(do_op("bksp", 7)?, 0);
        Ok(())
    }
}
