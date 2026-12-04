use std::io::prelude::*;
use std::fs::File;

fn main() {
    let mut file = File::open("input.txt").expect("Valid File");
    let mut contents = String::new();
    file.read_to_string(&mut contents);

    
}
