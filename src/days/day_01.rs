use std::io::{BufWriter, Write};

use aoclib_rs::{hash_map::histogram::histogram_sorted_by_val, prep_io, printwriteln};

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 1, example).unwrap();

    let contents: Vec<i64> = contents.iter().map(|v| v.parse().unwrap()).collect();

    let v = histogram_sorted_by_val(contents.into_iter());
    part1(&mut writer, &v);
    part2(&mut writer, &v);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, v: &[(i64, i64)]) {
    let l = v.len();
    let result = v[l - 1].0 * v[l - 2].0 * v[l - 3].0;
    printwriteln!(writer, "{}", result).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, v: &[(i64, i64)]) {
    let result = v[0].0 * v[1].0 * v[2].0;
    printwriteln!(writer, "{}", result).unwrap();
}
