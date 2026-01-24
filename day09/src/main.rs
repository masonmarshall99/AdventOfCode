fn main() {
    println!("Part 1: {}", part_1("input.txt"));

    println!("Part 2: {}", part_2("input.txt"));
}

fn part_1(file: &str) -> i64 {
    let contents = std::fs::read_to_string(file)
        .expect("Unable to read file.");
    
    let mut points: Vec<(i64, i64)> = Vec::new();
    for line in contents.lines() {
        let mut tokens = line.split(",");
        points.push((
            tokens.next().unwrap().parse().unwrap(),
            tokens.next().unwrap().parse().unwrap()
        ));
    }
    
    let mut max = 0;
    for i in 0..points.len() {
        for j in i+1..points.len() {
            let x_diff = (points[i].0 - points[j].0).abs() + 1;
            let y_diff = (points[i].1 - points[j].1).abs() + 1;
            let area = x_diff * y_diff;
            if area > max {
                max = area;
            }
        }
    }

    return max;
}

fn part_2(file: &str) -> u32 {
    return 0;
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_test() {
        assert_eq!(50, part_1("test_input.txt"));
    }
}
