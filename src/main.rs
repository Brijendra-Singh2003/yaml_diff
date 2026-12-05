mod yaml_parser;
mod utils;

use serde_yaml::Value;
use std::{collections::HashSet, env};

fn main() {
    let mut args: Vec<String> = Vec::new();
    let mut flags: HashSet<String> = HashSet::new();

    for arg in env::args() {
        if arg.starts_with("--") {
            flags.insert(arg);
        } else {
            args.push(arg);
        }
    }

    if args.len() < 3 {
        eprintln!("Usage: {} <arg1> <arg2>", args[0]);
        std::process::exit(1);
    }

    let mut yaml_old = utils::read_yaml_file(&args[1]).unwrap();
    let mut yaml_new = utils::read_yaml_file(&args[2]).unwrap();

    let mut data_old: Value = serde_yaml::from_str(&yaml_old).unwrap();
    let data_new: Value = serde_yaml::from_str(&yaml_new).unwrap();

    if flags.contains("--merge") {
        let mut tmp = data_new.clone();
        yaml_parser::upsert_yaml(&mut tmp, &data_old);
        data_old = tmp;
    }

    yaml_old = String::new();
    yaml_new = String::new();
    yaml_parser::print_yaml(&data_old, 0, &mut yaml_old);
    yaml_parser::print_yaml(&data_new, 0, &mut yaml_new);

    utils::print_yaml_diff(&yaml_old, &yaml_new);
}
