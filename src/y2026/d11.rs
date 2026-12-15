use std::ops::RangeInclusive;

use anyhow::Result;

struct Instruction {
    summand: i64,
    subtract: bool,

    /// true for greater than
    condition: Option<(bool, i64)>,
}

const EMPTY: RangeInclusive<i64> = 1..=0;

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if let Some((gt, thresh)) = self.condition
            && !condition_holds(gt, thresh, acc)
        {
            return acc;
        }

        if self.subtract {
            self.summand - acc
        } else {
            acc + self.summand
        }
    }

    fn backwards_range(
        &self,
        target: RangeInclusive<i64>,
    ) -> (RangeInclusive<i64>, RangeInclusive<i64>) {
        let ts = *target.start();
        let te = *target.end();
        let (ps, pe) = if self.subtract {
            (self.summand - te, self.summand - ts)
        } else {
            (ts - self.summand, te - self.summand)
        };

        if let Some((gt, thresh)) = self.condition {
            if gt {
                (ts..=te.min(thresh), ps.max(thresh + 1)..=pe)
            } else {
                (ts.max(thresh)..=te, ps..=pe.min(thresh - 1))
            }
        } else {
            (ps..=pe, EMPTY)
        }
    }
}

fn condition_holds(gt: bool, thresh: i64, value: i64) -> bool {
    if gt { value > thresh } else { value < thresh }
}

fn merge_ranges(a: RangeInclusive<i64>, b: RangeInclusive<i64>) -> Option<RangeInclusive<i64>> {
    if a.is_empty() {
        return Some(b);
    }
    if b.is_empty() {
        return Some(a);
    }

    let a_s = *a.start();
    let a_e = *a.end();
    let b_s = *b.start();
    let b_e = *b.end();

    if b_s > a_e + 1 || a_s > b_e + 1 {
        // gap between the ranges
        return None;
    }

    Some(a_s.min(b_s)..=a_e.max(b_e))
}

fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(|line| {
            let mut split = line.split_whitespace().skip(2);
            let a = split.next().unwrap();
            split.next();
            let b = split.next().unwrap();

            let subtract = b == "acc";
            let summand = if subtract { a } else { b }.parse().unwrap();

            let condition = if split.next().is_some() {
                split.next();
                let gt = split.next().unwrap() == ">";
                let thresh: i64 = split.next().unwrap().parse().unwrap();
                Some((gt, thresh))
            } else {
                None
            };

            Instruction {
                summand,
                subtract,
                condition,
            }
        })
        .collect()
}

pub fn solve(input: &str) -> Result<(i64, i64)> {
    let instructions = parse(input);

    let mut acc = 2026;
    for instruction in &instructions {
        acc = instruction.apply(acc);
    }

    let mut ranges = vec![];
    let mut new_ranges = vec![];
    ranges.push(2026..=2026);

    for instruction in instructions.iter().rev() {
        new_ranges.clear();

        for range in &ranges {
            let (a, b) = instruction.backwards_range(range.clone());
            new_ranges.push(a);
            new_ranges.push(b);
        }

        new_ranges.sort_by_key(|r| *r.start());
        ranges.clear();
        let mut prev_range = new_ranges[0].clone();
        for range in new_ranges.iter().skip(1) {
            let range = range.clone();
            if let Some(merged) = merge_ranges(prev_range.clone(), range.clone()) {
                prev_range = merged;
            } else {
                ranges.push(prev_range);
                prev_range = range;
            }
        }
        ranges.push(prev_range);
    }

    let nr_possible_inputs = ranges
        .into_iter()
        .map(|range| range.end() - range.start() + 1)
        .sum();
    Ok((acc, nr_possible_inputs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple() {
        let range = 2838..=2838;
        let instr = Instruction {
            summand: 5677,
            subtract: true,
            condition: Some((true, 2838)),
        };
        let (a, b) = instr.backwards_range(range);
        dbg!(&a, &b);

        let merged = merge_ranges(a, b);
        assert_eq!(merged, Some(2838..=2839));
    }
}
