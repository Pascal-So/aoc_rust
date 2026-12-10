use anyhow::Result;

/// Determine a single letter at zero-based position
fn lookup(seed: &[u8], mut pos: i64) -> u8 {
    let seed_len = seed.len() as i64;
    while pos >= seed_len {
        let n = (-1 + (1 + 8 * (pos - seed_len)).isqrt()) / 2;
        let start_of_current_group = seed_len + n * (n + 1) / 2;
        let within_group = pos - start_of_current_group;
        pos = 2 * (n + 1) - within_group - 2;
    }
    seed[pos as usize]
}

fn find_pass(seed: &str, start: usize, len: usize) -> String {
    let mut out = String::new();
    for p in 0..len {
        let pos = start + p;
        out.push(lookup(seed.as_bytes(), pos as i64 - 1) as char)
    }

    out
}

pub fn solve(input: &str) -> Result<(String, String)> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start: usize = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let length: usize = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();

    Ok((
        find_pass(seed, start, length),
        find_pass(seed, start + 100000000000000, length),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookup() {
        assert_eq!(lookup(b"abcd", 2), b'c');
        assert_eq!(lookup(b"abcde", 5), b'a');
        assert_eq!(lookup(b"abcde", 6), b'c');
        assert_eq!(lookup(b"abcde", 7), b'b');
        assert_eq!(lookup(b"abcdeacb", 6), b'c');
        assert_eq!(lookup(b"abcde", 59), b'd');
    }
}
