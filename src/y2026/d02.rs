use anyhow::Result;

// roygbv
fn parse(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown char {c}"),
    }
}

pub fn solve(input: &str) -> Result<(i32, i32)> {
    let mut a = 0;
    let mut b = 0;

    let mut counts = [0; 6];

    let mut pos = 0;
    for c in input.trim().chars() {
        let next = parse(c);
        counts[next as usize] += 1;

        a += next - pos;
        if next <= pos {
            a += 6;
        }
        pos = next;
    }

    pos = 0;
    for i in 0..6 {
        let col_pos = (6 - i) % 6;
        let count = counts[col_pos as usize];
        if count > 0 {
            b += col_pos - pos;
            if col_pos <= pos {
                b += 6;
            }
            pos = col_pos;

            b += (count - 1) * 6;
        }
    }

    Ok((a, b))
}
