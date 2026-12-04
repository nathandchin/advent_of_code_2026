use color_eyre::Result;

fn main() -> Result<()> {
    println!(
        "{}",
        count_squares(&std::io::read_to_string(std::io::stdin())?.into_bytes())
    );
    Ok(())
}

fn check_square_bottom(bs: &[u8], width: usize, top_left: usize, len: usize) -> bool {
    let bl = top_left + (width * len);
    let br = bl + len;
    bs.get(bl) == Some(&b'#') && bs.get(br) == Some(&b'#')
}

fn count_squares(bs: &[u8]) -> usize {
    let map_width = bs.iter().position(|&b| b == b'\n').unwrap() + 1; // Include the newline
    let mut res = 0;

    let mut i = 0;
    while i < bs.len() {
        if bs[i] == b'#' {
            let top_left = i;
            let mut top_right = i + 1;
            while let Some(&tr) = bs.get(top_right)
                && tr != b'\n'
            {
                if bs[top_right] == b'#' {
                    if check_square_bottom(bs, map_width, top_left, top_right - top_left) {
                        res += 1;
                    }
                }
                top_right += 1;
            }
        }

        i += 1;
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1() {
        let map = b"#...#\n\
                    .....\n\
                    .....\n\
                    .....\n\
                    #...#\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample2() {
        let map = b".#..#\n\
                    .....\n\
                    .....\n\
                    .#..#\n\
                    .....\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample3() {
        let map = b".....\n\
                    .....\n\
                    .##..\n\
                    .##..\n\
                    .....\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample4() {
        let map = b"#.###\n\
                    .##.#\n\
                    ##.##\n\
                    .#.#.\n\
                    .##.#\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample5() {
        let map = b"#..#\n\
                    .##.\n\
                    .##.\n\
                    #..#\n\
                    #..#\n";
        assert_eq!(count_squares(map), 2)
    }

    #[test]
    fn test_sample6() {
        let map = b"#...#\n\
                    .....\n\
                    ..#.#\n\
                    .....\n\
                    #.#.#\n";
        assert_eq!(count_squares(map), 2)
    }

    #[test]
    fn test_sample7() {
        let map = b"#...#..\n\
                    .......\n\
                    ..#...#\n\
                    .......\n\
                    #...#..\n\
                    .......\n\
                    ..#...#\n";
        assert_eq!(count_squares(map), 2)
    }

    #[test]
    fn test_sample8() {
        let map = b".##..\n\
                    .##.#\n\
                    .....\n\
                    #.##.\n\
                    ..##.\n";
        assert_eq!(count_squares(map), 2)
    }

    #[test]
    fn test_sample9() {
        let map = b"#.#.#\n\
                    .....\n\
                    #.#.#\n\
                    .....\n\
                    #.#.#\n";
        assert_eq!(count_squares(map), 5)
    }

    #[test]
    fn test_sample10() {
        let map = b"#####\n\
                    #####\n\
                    #####\n\
                    #####\n\
                    #####\n";
        assert_eq!(count_squares(map), 30)
    }
}
