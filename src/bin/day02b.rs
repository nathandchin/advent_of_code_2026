use std::collections::HashMap;

use color_eyre::Result;

fn main() -> Result<()> {
    let mut program = prog_from_bytes(&std::io::read_to_string(std::io::stdin())?.into_bytes());

    println!("{}", calc(&mut program));

    Ok(())
}

type Program = HashMap<u8, usize>;

fn prog_from_bytes(s: &[u8]) -> Program {
    let mut bag: Program = HashMap::new();
    for b in s {
        bag.entry(*b).and_modify(|c| *c += 1).or_insert(1);
    }
    bag
}

fn calc(program: &mut Program) -> usize {
    const PATTERN: &[u8] = b"roygbv";
    let mut pos: usize = 0;
    let mut res = 0;

    while let Some((_, c)) = pop_best(program, PATTERN[pos]) {
        pos = (pos + c) % PATTERN.len();
        res += c;
    }

    res
}

fn pop_best(bag: &mut Program, curr: u8) -> Option<(u8, usize)> {
    if bag.is_empty() {
        return None;
    }

    let bests = match curr {
        b'r' => b"rvbgyo",
        b'o' => b"orvbgy",
        b'y' => b"yorvbg",
        b'g' => b"gyorvb",
        b'b' => b"bgyorv",
        b'v' => b"vbgyor",
        _ => unreachable!(),
    };

    for (i, b) in bests.iter().enumerate() {
        if let Some(c) = bag.remove(b) {
            if c > 1 {
                bag.insert(*b, c - 1);
            }
        } else {
            continue;
        }

        return Some((*b, 6 - i));
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pop_best() {
        let mut bag: Program = HashMap::new();
        for b in *b"rybryb" {
            bag.entry(b).and_modify(|c| *c += 1).or_insert(1);
        }

        assert_eq!(pop_best(&mut bag, b'r'), Some((b'r', 6)));
        assert_eq!(pop_best(&mut bag, b'r'), Some((b'r', 6)));
        assert_eq!(pop_best(&mut bag, b'r'), Some((b'b', 4)));
        assert_eq!(pop_best(&mut bag, b'b'), Some((b'b', 6)));
        assert_eq!(pop_best(&mut bag, b'b'), Some((b'y', 4)));
        assert_eq!(pop_best(&mut bag, b'y'), Some((b'y', 6)));
        assert_eq!(pop_best(&mut bag, b'y'), None);
    }

    #[test]
    fn test_sample1() {
        let mut program = prog_from_bytes(b"rybryb");
        assert_eq!(calc(&mut program), 32);
    }

    #[test]
    fn test_sample2() {
        let mut program = prog_from_bytes(b"vrvbvg");
        assert_eq!(calc(&mut program), 33);
    }

    #[test]
    fn test_sample3() {
        let mut program = prog_from_bytes(b"groovyyoyo");
        assert_eq!(calc(&mut program), 55);
    }

    #[test]
    fn test_sample4() {
        let mut program = prog_from_bytes(b"roygbvroygbvroygbv");
        assert_eq!(calc(&mut program), 103);
    }
}
