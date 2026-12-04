#![allow(non_snake_case)]
use std::fs;
use regex::Regex;
use std::str::FromStr;

const RED_MAX: usize = 12;
const GREEN_MAX: usize = 13;
const BLUE_MAX: usize = 14;

fn main() {
    
    //let filepath = "test";
    let filepath = "input";
    let content = fs::read_to_string(filepath)
        .expect("Unable to read file.");
    let gameReg = Regex::new(r"Game (?<gameNo>\d+): (?<game>(\d+ \w+([,;] )?)+)").unwrap();
    let cubeReg = Regex::new(r"(?<number>\d+) (?<colour>(blue)|(red)|(green))").unwrap();

    let iter = gameReg.captures_iter(&content);

    let mut total = 0; //part 1 result
    let mut power = 0; //part 2 result
    for gameCap in iter {
        let mut gameValid = true;
        let gameno = usize::from_str(&gameCap["gameNo"]).unwrap();
        let game = &gameCap["game"];
        
        let (mut redMin, mut blueMin, mut greenMin) = (0, 0, 0);


        // look through the game to make sure it's possible
        let rounds = game.split(';');
        for r in rounds {
            let cubes = r.split(',');
            for c in cubes {
                //println!("{c}");
                let cubeCap = cubeReg.captures(&c).unwrap();
                let cubeCol = &cubeCap["colour"];
                let cubeNum = usize::from_str(&cubeCap["number"]).unwrap();
                 
                let mut colMax = 0;
                match cubeCol {
                    "blue" => {colMax = BLUE_MAX;
                        blueMin = if cubeNum > blueMin {cubeNum} else {blueMin}},
                    "red" => {colMax = RED_MAX; 
                        redMin = if cubeNum > redMin {cubeNum} else {redMin}},
                    "green" => {colMax = GREEN_MAX;
                        greenMin = if cubeNum > greenMin{cubeNum} else {greenMin}},
                    _ => colMax = 0,
                }

                if cubeNum > colMax {
                    gameValid = false;
                }

            }
        }
        
        if gameValid {
            total += gameno;        
        }
        power += redMin * blueMin * greenMin;
    }

    println!("Validity Total {total}");
    println!("Power Total {power}");
    
} 
