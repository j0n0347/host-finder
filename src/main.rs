use std::io;

use clap::Parser;
use pnet::datalink;

#[derive(Parser, Debug)]
pub struct Cli {
    address: String,
}

fn main() {
    let mut selection = String::new();
    println!("Select interface to scan network:");
    let interfaces = datalink::interfaces();
    for (i, interface) in interfaces.iter().enumerate() {
        println!("-{}: {}", i, interface);
    }
    io::stdin()
        .read_line(&mut selection)
        .expect("Failed to read line");

    let interface: usize = selection.trim().parse().expect("Input not an integer");
    println!("Selected {}", &interfaces[interface]);
}
