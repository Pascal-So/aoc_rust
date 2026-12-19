#![allow(clippy::too_many_arguments)]

pub mod d01;
pub mod d02;
pub mod d03;
pub mod d04;
pub mod d05;
pub mod d06;
pub mod d07;
pub mod d08;
pub mod d09;
pub mod d10;
pub mod d11;
pub mod d12;

#[cfg(test)]
mod tests {
    use crate::{coords::Coords, test_task};

    test_task! { y2026, d01, example, (186276, 193050) }
    test_task! { y2026, d01, full, (71020800, 31507434) }

    test_task! { y2026, d02, example_1, (11, _) }
    test_task! { y2026, d02, example_2, (30, _) }
    test_task! { y2026, d02, example_3, (35, _) }
    test_task! { y2026, d02, example_4, (_, 32) }
    test_task! { y2026, d02, example_5, (_, 33) }
    test_task! { y2026, d02, example_6, (_, 55) }
    test_task! { y2026, d02, example_7, (_, 103) }
    test_task! { y2026, d02, full, (3341, 5497) }

    test_task! { y2026, d03, example_1, (1, 1) }
    test_task! { y2026, d03, example_4, (1, 5) }
    test_task! { y2026, d03, example_5, (2, 2) }
    test_task! { y2026, d03, example_10, (30, _) }
    test_task! { y2026, d03, example_11, (_, 1) }
    test_task! { y2026, d03, example_14, (_, 6) }
    test_task! { y2026, d03, example_15, (_, 6) }
    test_task! { y2026, d03, example_16, (_, 196) }
    test_task! { y2026, d03, full, (364, 1594) }

    test_task! { y2026, d04, example_1, (16, _) }
    test_task! { y2026, d04, example_2, (_, 16) }
    test_task! { y2026, d04, full, (8048, 1846) }

    test_task! { y2026, d05, example, (4268, 35332647) }
    test_task! { y2026, d05, full, (17925, 41404222) }

    test_task! { y2026, d06, example, (6, Coords { x:12, y:22 }) }
    test_task! { y2026, d06, full, (625, Coords{ x: 43, y: 37 }) }

    test_task! { y2026, d07, example, (Coords { x: 10185, y: 13797 }, None) }
    // test_task! { y2026, d07, full, (Coords { x: 16570, y: 19483 }, Some(Coords { x: 19764, y: 17662 })) }

    test_task! { y2026, d08, example, ("dceacbed".to_string(), "edebcaac".to_string()) }
    test_task! { y2026, d08, full, ("shjgrcqwhjqcshqc".to_string(), "csjhwqgrccjgrcsh".to_string()) }

    test_task! { y2026, d09, example_1, (290521, 662985) }
    test_task! { y2026, d09, example_2, (50104, 50104) }
    test_task! { y2026, d09, example_3, (1853455, 2663193) }
    // test_task! { y2026, d09, full, (7972978718, 8699919838) }

    test_task! { y2026, d10, example, (48384, 21 * 16 * 34) }
    test_task! { y2026, d10, full, (46134067200, 951400800) }

    test_task! { y2026, d11, example, (3545, 40) }
    test_task! { y2026, d11, full, (35083925, 133742684096692) }

    test_task! { y2026, d12, example, (19472200, 0) }
    // test_task! { y2026, d12, full, (992837375367356, 0) }
}
