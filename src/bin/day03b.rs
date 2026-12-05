use color_eyre::Result;

fn main() -> Result<()> {
    println!(
        "{}",
        count_squares(&std::io::read_to_string(std::io::stdin())?.into_bytes())
    );
    Ok(())
}

fn check_square_bottom(bs: &[u8], width: usize, top_left: usize, top_right: usize) -> bool {
    let len = top_right - top_left;
    let bl = top_left + (width * len);
    let br = bl + len;
    if bs.get(bl) == Some(&b'#') && bs.get(br) == Some(&b'#') {
        true
    } else {
        check_square_bottom_tilted(bs, width, top_left, top_right) == Some(true)
    }
}

fn check_square_bottom_tilted(
    bs: &[u8],
    width: usize,
    top_left: usize,
    top_right: usize,
) -> Option<bool> {
    let span_right = (top_right % width).checked_sub(top_left % width)?;
    let span_down = (top_right / width).checked_sub(top_left / width)?;

    let bl = top_left.checked_sub(span_down)? + (span_right * width);
    let br = top_right.checked_sub(span_down)? + (span_right * width);

    if (bl / width) < (top_left / width) || (bl % width) > (top_left % width) {
        return Some(false);
    }

    Some(bs.get(bl) == Some(&b'#') && bs.get(br) == Some(&b'#'))
}

fn count_squares(bs: &[u8]) -> usize {
    let map_width = bs.iter().position(|&b| b == b'\n').unwrap() + 1; // Include the newline
    let mut res = 0;

    let mut top_left = 0;
    while top_left < bs.len() {
        if bs[top_left] == b'#' {
            for line in (top_left / map_width)..(bs.len() / map_width) {
                let l = (line * map_width) + (top_left % map_width) + 1;
                for top_right in l..((line + 1) * map_width - 1) {
                    if (bs[top_right]) == b'#' {
                        if check_square_bottom(bs, map_width, top_left, top_right) {
                            res += 1;
                        }
                    }
                }
            }
        }

        top_left += 1;
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1a() {
        let map = b"#...#\n\
                    .....\n\
                    .....\n\
                    .....\n\
                    #...#\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample4() {
        let map = b"#.###\n\
                    .##.#\n\
                    ##.##\n\
                    .#.#.\n\
                    .##.#\n";
        assert_eq!(count_squares(map), 5)
    }

    #[test]
    fn test_sample11() {
        let map = b".#...\n\
                    ....#\n\
                    .....\n\
                    #....\n\
                    ...#.\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample12() {
        let map = b"..#..\n\
                    .....\n\
                    #...#\n\
                    .....\n\
                    ..#..\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample13() {
        let map = b"....#..\n\
                    .......\n\
                    #......\n\
                    .......\n\
                    ......#\n\
                    .......\n\
                    ..#....\n";
        assert_eq!(count_squares(map), 1)
    }

    #[test]
    fn test_sample14() {
        let map = b"#..#..#\n\
                    .......\n\
                    .......\n\
                    #..#..#\n\
                    .......\n\
                    .......\n\
                    #..#..#\n";
        assert_eq!(count_squares(map), 6)
    }

    #[test]
    fn test_sample15() {
        let map = b"..#....\n\
                    ....#..\n\
                    .#....#\n\
                    ...#...\n\
                    #....#.\n\
                    ..#....\n\
                    ....#..\n";
        assert_eq!(count_squares(map), 6)
    }

    #[test]
    fn test_sample16() {
        let map = b"#######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n";
        assert_eq!(count_squares(map), 196)
    }
}
