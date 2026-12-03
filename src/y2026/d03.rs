use anyhow::Result;

pub fn solve(input: &str) -> Result<(i32, i32)> {
    let lines: Vec<&str> = input.lines().collect();

    let mut tree_coords = vec![];
    for (y, row) in lines.iter().enumerate() {
        for (x, char) in row.chars().enumerate() {
            if char == '#' {
                tree_coords.push((x, y));
            }
        }
    }

    let mut a = 0;
    let mut b = 0;

    let tree_at = |x: usize, y: usize| {
        lines
            .get(y)
            .and_then(|line| line.as_bytes().get(x))
            .copied()
            == Some(b'#')
    };

    for (idx, (xa, ya)) in tree_coords.iter().enumerate() {
        for (xb, yb) in &tree_coords[..idx] {
            if xb >= xa {
                continue;
            }

            let dy = ya - yb;
            let dx = xa - xb;

            let xc = xb + dy;
            let Some(yc) = yb.checked_sub(dx) else {
                continue;
            };

            let xd = xa + dy;
            let Some(yd) = ya.checked_sub(dx) else {
                continue;
            };

            if tree_at(xc, yc) && tree_at(xd, yd) {
                if dy == 0 {
                    a += 1;
                }
                b += 1;
            }
        }
    }

    Ok((a, b))
}
