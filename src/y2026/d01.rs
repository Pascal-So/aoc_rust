use anyhow::Result;

use crate::io::parse_entries;

pub fn solve(input: &str) -> Result<(i32, i32)> {
    let mut a = 1;
    let mut b = 1;

    let mut nums = parse_entries::<i32>(input, '\n')?;
    nums.sort();

    let mut chunks: Vec<_> = nums
        .chunk_by(|a, b| a == b)
        .map(|chunk| (chunk.len(), chunk[0]))
        .collect();
    chunks.sort();
    for chunk in &chunks[..3] {
        b *= chunk.1;
    }

    chunks.reverse();
    for chunk in &chunks[..3] {
        a *= chunk.1;
    }

    Ok((a, b))
}
