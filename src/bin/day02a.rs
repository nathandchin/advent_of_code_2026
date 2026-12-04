use color_eyre::Result;

fn main() -> Result<()> {
    let program = std::io::read_to_string(std::io::stdin())?;

    println!("{}", calc(&program.into_bytes()));

    Ok(())
}

fn calc(program: &[u8]) -> usize {
    const PATTERN: &[u8] = b"roygbv";
    let mut pos: usize = 1;
    let mut res = 1;

    for b in program {
        loop {
            res += 1;
            pos = (pos + 1) % PATTERN.len();
            if PATTERN[pos] == *b {
                break;
            }
        }
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1() {
        let program = b"roygbv";
        assert_eq!(calc(program), 11);
    }

    #[test]
    fn test_sample2() {
        let program = b"vbgyor";
        assert_eq!(calc(program), 30);
    }

    #[test]
    fn test_sample3() {
        let program = b"vvvvvv";
        assert_eq!(calc(program), 35);
    }
}
