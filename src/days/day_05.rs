use std::{
    collections::HashMap,
    io::{BufWriter, Write},
    sync::LazyLock,
};

use aoclib_rs::{prep_io, printwriteln};

use regex::Regex;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Append(i64),
    Mult(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Backspace,
}

impl Op {
    fn new(s: &str) -> Self {
        static APPEND_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\[([0-9]+)\]$").unwrap());
        static MULT_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\[\*([0-9]+)\]$").unwrap());
        static DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[/([0-9]+)\]$").unwrap());
        static REPLACE_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\[([0-9]+)->([0-9]+)\]$").unwrap());

        if s == "[oct]" {
            Self::Oct
        } else if s == "[bksp]" {
            Self::Backspace
        } else if let Some(caps) = APPEND_RE.captures(s) {
            Self::Append(caps[1].parse().unwrap())
        } else if let Some(caps) = MULT_RE.captures(s) {
            Self::Mult(caps[1].parse().unwrap())
        } else if let Some(caps) = DIV_RE.captures(s) {
            Self::Div(caps[1].parse().unwrap())
        } else if let Some(caps) = REPLACE_RE.captures(s) {
            Self::Replace(caps[1].parse().unwrap(), caps[2].parse().unwrap())
        } else {
            panic!("bad input");
        }
    }

    fn apply(&self, i: i64) -> i64 {
        match self {
            Self::Append(op) => i * 10 + op,
            Self::Mult(op) => i * op,
            Self::Div(op) => i / op,
            Self::Replace(old, new) => i
                .to_string()
                .replace(&old.to_string(), &new.to_string())
                .parse()
                .unwrap(),
            Self::Oct => format!("{:o}", i).parse().unwrap(),
            Self::Backspace => i / 10,
        }
    }
}

#[derive(Clone, Debug, derive_more::Deref, derive_more::DerefMut)]
struct Ops(Vec<Op>);

impl From<&str> for Ops {
    fn from(s: &str) -> Self {
        Self(s.split_whitespace().map(Op::new).collect())
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 5, example).unwrap();

    let ops = Ops::from(contents[0]);

    part1(&mut writer, &ops);
    part2(&mut writer, &ops);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, ops: &Ops) {
    let total = find_reachable(ops, Some(3));
    printwriteln!(writer, "{}", total).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, ops: &Ops) {
    let total = find_reachable(ops, None);
    printwriteln!(writer, "{}", total).unwrap();
}

/// Finds the set of all unique numbers reachable with `ops`, recursively, starting at `i` and
/// having pressed `presses` buttons already. If `limit` is `Some`, then finds the set reachable up
/// to `limit` button presses. Otherwise, finds set reachable with unlimited button presses.
///
/// `reachable` is a map from the reachable numbers to the amount of button presses needed to reach
/// that number. If `limit` is `Some`, then the number of button presses recorded is the minimum
/// number of button presses, otherwise it's just the first number of button presses that we saw
/// that got there.
fn find_reachable_rec(
    ops: &Ops,
    reachable: &mut HashMap<i64, i64>,
    i: i64,
    presses: i64,
    limit: Option<i64>,
) {
    const MICROWAVE_DIGIT_LIMIT: usize = 4;

    let min_presses = reachable.get(&i);

    // 2 cases covered here:
    // * if `limit` is `None`, then it's easy: we already have the reached number in our set, so
    //   we're done.
    // * however, if `limit` is `Some`, then we need to keep track of how many presses it took to
    //   get here. If `mp > presses` then we reached this number before, but at a higher number of
    //   button presses. We need to continue iterating now that we have a lower number of button
    //   presses, because we could reach other numbers with more button presses than we did last
    //   time we saw this number.
    if let Some(mp) = min_presses
        && (limit.is_none() || *mp <= presses)
    {
        return;
    }

    if let Some(limit) = limit
        && presses > limit
    {
        return;
    }

    if format!("{}", i).len() > MICROWAVE_DIGIT_LIMIT {
        return;
    }

    reachable.insert(i, presses);

    ops.iter()
        .for_each(|op| find_reachable_rec(ops, reachable, op.apply(i), presses + 1, limit));
}

/// Finds the sum of all unique numbers reachable with `ops`. If `limit` is `Some`, then finds the
/// sum of all reachable up to `limit` button presses. Otherwise, finds sum of all reachable with
/// unlimited button presses.
fn find_reachable(ops: &Ops, limit: Option<i64>) -> i64 {
    let mut reachable = HashMap::new();
    find_reachable_rec(ops, &mut reachable, 0, 0, limit);
    reachable.keys().sum()
}
