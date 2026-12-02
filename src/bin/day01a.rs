use std::collections::HashMap;

use color_eyre::Result;

fn main() -> Result<()> {
    let mut counts = HashMap::new();
    for val in std::io::read_to_string(std::io::stdin())?
        .lines()
        .map(|l| str::parse::<u32>(l).unwrap())
    {
        counts
            .entry(val)
            .and_modify(|c: &mut u32| *c += 1)
            .or_insert(1);
    }
    let mut top = counts.into_iter().collect::<Vec<_>>();
    top.sort_by_key(|(_, c)| *c);
    let res = &top[top.len() - 3..]
        .iter()
        .map(|(v, _)| *v)
        .reduce(|acc, o| acc * o)
        .unwrap();
    println!("{res}");

    Ok(())
}
