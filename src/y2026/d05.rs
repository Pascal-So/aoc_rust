use std::collections::HashSet;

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

#[derive(Copy, Clone)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

fn parse_button(s: &str) -> Result<Button> {
    if let Some((a, b)) = s.split_once("->") {
        return Ok(Button::Replace(a.parse()?, b.parse()?));
    }

    if let Some(val) = s.strip_prefix('*') {
        return Ok(Button::Multiply(val.parse()?));
    }
    if let Some(val) = s.strip_prefix('/') {
        return Ok(Button::Divide(val.parse()?));
    }

    if s == "oct" {
        return Ok(Button::Octal);
    }

    if s == "bksp" {
        return Ok(Button::Backspace);
    }

    Ok(Button::Append(s.parse()?))
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct State(i32);

impl State {
    fn new() -> Self {
        Self(0)
    }

    fn as_base_10(self) -> Vec<i32> {
        if self.0 == 0 {
            return vec![0];
        }
        let mut v = vec![];
        let mut a = self.0;
        while a > 0 {
            v.push(a % 10);
            a /= 10;
        }
        v
    }

    fn from_base_10(v: Vec<i32>) -> Self {
        let mut a = 0;
        let mut base = 1;
        for digit in v {
            a += digit * base;
            base *= 10;
        }
        Self(a)
    }

    fn safe_replace(self, new_value: i32) -> Self {
        if new_value > 9999 {
            self
        } else {
            Self(new_value)
        }
    }

    fn apply(self, button: Button) -> Self {
        match button {
            Button::Append(val) => self.safe_replace(self.0 * 10 + val),
            Button::Multiply(val) => self.safe_replace(self.0 * val),
            Button::Divide(val) => Self(self.0 / val),
            Button::Replace(a, b) => {
                let base_10 = self.as_base_10();
                let rep = base_10
                    .into_iter()
                    .map(|d| if d == a { b } else { d })
                    .collect();
                Self::from_base_10(rep)
            }
            Button::Octal => {
                let mut oct = 0;
                let mut a = self.0;
                let mut base = 1;

                while a > 0 {
                    oct += (a % 8) * base;
                    a /= 8;
                    base *= 10;
                }
                self.safe_replace(oct)
            }
            Button::Backspace => Self(self.0 / 10),
        }
    }
}

pub fn solve(input: &str) -> Result<(i32, i32)> {
    let buttons: Vec<Button> = input
        .split('[')
        .filter_map(|button| {
            if button.trim() == "" {
                None
            } else {
                Some(parse_button(button.split_once(']').unwrap().0).unwrap())
            }
        })
        .collect();

    let mut reachable = HashSet::new();

    let state = State::new();
    reachable.insert(state);
    for a in &buttons {
        let state = state.apply(*a);
        reachable.insert(state);

        for b in &buttons {
            let state = state.apply(*b);
            reachable.insert(state);
            for c in &buttons {
                let state = state.apply(*c);
                reachable.insert(state);
            }
        }
    }
    let a: i32 = reachable.into_iter().map(|r| r.0).sum();

    let mut reachable = HashSet::new();
    let mut open = vec![State::new()];

    while let Some(current) = open.pop() {
        if reachable.contains(&current) {
            continue;
        }
        reachable.insert(current);

        for b in &buttons {
            let next = current.apply(*b);
            open.push(next);
        }
    }
    let b: i32 = reachable.into_iter().map(|r| r.0).sum();
    Ok((a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_reach_5() {
        let state = State::new()
            .apply(Button::Append(9))
            .apply(Button::Octal)
            .apply(Button::Divide(2));
        assert_eq!(state.0, 5);
    }

    #[test]
    fn test_reach_89() {
        let state = State::new()
            .apply(Button::Append(9))
            .apply(Button::Multiply(9))
            .apply(Button::Replace(1, 9));
        assert_eq!(state.0, 89);
    }

    #[test]
    fn test_octal() {
        let mut state = State(123);
        state = state.apply(Button::Octal);
        assert_eq!(state.0, 173);
        state = state.apply(Button::Octal);
        assert_eq!(state.0, 255);
    }

    #[test]
    fn test_repl_zero() {
        let state = State::new().apply(Button::Replace(0, 8));
        assert_eq!(state.0, 8);
    }
}
