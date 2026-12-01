use std::{
    collections::HashMap,
    io::{BufWriter, Write},
};

use aoclib_rs::{prep_io, printwriteln};

pub fn run() {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 1).unwrap();

    let contents: Vec<i64> = contents.iter().map(|v| v.parse().unwrap()).collect();

    let mut hm: HashMap<i64, i64> = HashMap::new();
    contents.iter().for_each(|n| {
        hm.entry(*n).and_modify(|e| *e += 1).or_insert(1);
    });

    let mut v: Vec<(i64, i64)> = hm.into_iter().collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.1));

    part1(&mut writer, &v);
    part2(&mut writer, &v);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, v: &[(i64, i64)]) {
    let result = v[0].0 * v[1].0 * v[2].0;
    printwriteln!(writer, "{}", result).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, v: &[(i64, i64)]) {
    let result = v[v.len() - 1].0 * v[v.len() - 2].0 * v[v.len() - 3].0;
    printwriteln!(writer, "{}", result).unwrap();
}
