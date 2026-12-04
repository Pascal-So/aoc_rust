use anyhow::Result;

pub fn solve_line(line: &str) -> i32 {
    let len = line.len();

    'periods: for p in 1..len {
        let mut wrapped = vec![None; p];
        for (idx, c) in line.chars().enumerate() {
            if c == '?' {
                continue;
            }

            let prev = &mut wrapped[idx % p];

            match prev {
                Some(pc) if *pc == c => continue,
                Some(_) => continue 'periods,
                None => *prev = Some(c),
            }
        }

        return p as i32;
    }

    len as i32
}

pub fn solve(input: &str) -> Result<(i32, i32)> {
    let mut a = 0;

    for line in input.lines() {
        a += solve_line(line);
    }

    let merged = input.replace("\n", "");
    let b = solve_line(&merged);

    Ok((a, b))
}
