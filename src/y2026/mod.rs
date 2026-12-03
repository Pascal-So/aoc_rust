pub mod d01;
pub mod d02;

#[cfg(test)]
mod tests {
    use crate::test_task;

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
}
