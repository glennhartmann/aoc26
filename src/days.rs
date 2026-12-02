mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;
mod day_09;
mod day_10;
mod day_11;
mod day_12;

pub fn run(day: u8, example: bool) {
    match day {
        1 => day_01::run(example),
        2 => day_02::run(example),
        3 => day_03::run(example),
        4 => day_04::run(example),
        5 => day_05::run(example),
        6 => day_06::run(example),
        7 => day_07::run(example),
        8 => day_08::run(example),
        9 => day_09::run(example),
        10 => day_10::run(example),
        11 => day_11::run(example),
        12 => day_12::run(example),
        0 | 13..=u8::MAX => panic!("invalid day"),
    };
}
