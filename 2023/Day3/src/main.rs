#![allow(non_snake_case)]

use std::fs;


fn main() {
    let filename = "test";
    //let filename = "input"; 
    let content = fs::read_to_string(filename)
        .expect("Unable to read file.");
    
}
