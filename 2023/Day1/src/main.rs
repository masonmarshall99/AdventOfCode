#![allow(non_snake_case)]
use std::fs;

fn main() {
    println!("Output Numbers:");

    //let filepath = "test";
    let filepath = "input";
    let content = fs::read_to_string(filepath)
        .expect("Unable to read file.");
    let lines = content.split("\n");
    
    let digits: Vec<char> = vec!['0','1','2','3','4','5','6','7','8','9'];
    let words: Vec<&str> = vec!["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    let mut total: usize = 0;
        
    for line in lines{
        
        let mut firstFound: bool = false;
        let mut lastFound: bool = false;
        let mut first: usize = 0;
        let mut last: usize = 0;

        // find first
        for i in 0..line.len()+1 {
            //let slice = &line[0..i];
            //println!("{slice}");
            for j in 0..10 {
                if line[0..i].contains(words[j]) || line[0..i].contains(digits[j]) {
                    first = j;
                    firstFound = true;
                    break;
                }
            }
            if firstFound { break; }
        }
        if !firstFound { println!("Panic!! First not found."); }

        // find last
        for i in 0..line.len()+1 {
            //let slice = &line[line.len()-i..line.len()];
            //println!("{slice}");
            for j in 0..10 {
                if line[line.len()-i..line.len()].contains(words[j]) || line[line.len()-i..line.len()].contains(digits[j]) {
                    last = j;
                    lastFound = true;
                    break;
                }
            }
            if lastFound { break; }
        }

        if !lastFound { println!("Panic!! Last not found."); }

        let num = first*10 + last;
        println!("{line}: {num}");

        total += num;
        first = 0;
        last = 0;
    }
    println!("Total: {total}");
}
