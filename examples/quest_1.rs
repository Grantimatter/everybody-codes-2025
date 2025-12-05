fn main() {
    let note = std::fs::read_to_string("./notes/part_1").expect("Should be able to read the file");
    let (answer_pt1, _, _) = solution(&note);
    let note =
        std::fs::read_to_string("./notes/quest_1_pt2").expect("Should be able to read the file");
    let (_, answer_pt2, _) = solution(&note);
    let note =
        std::fs::read_to_string("./notes/quest_1_pt3").expect("Should be able to read the file");
    let (_, _, answer_pt3) = solution(&note);

    println!("Part 1 answer: {answer_pt1}");
    println!("Part 2 answer: {answer_pt2}");
    println!("Part 3 answer: {answer_pt3}");
}

fn solution(note: &str) -> (&str, &str, &str) {
    let lines: Vec<&str> = note.lines().collect();
    let names: Vec<&str> = lines[0].trim().split(",").collect();
    let mut names_pt3: Vec<&str> = names.clone();
    let command_list: Vec<&str> = lines[2].trim().split(",").collect();

    let mut position_pt1: i32 = 0;
    let mut position_pt2: i32 = 0;

    for command in &command_list {
        let mut position_pt3 = 0;
        let mut distance: i32 = command[1..].trim().parse::<i32>().unwrap();
        if &command[0..1] == "L" {
            distance = -(distance);
        }

        position_pt1 = (position_pt1 + distance).clamp(0, names.len() as i32 - 1);

        for _ in 0..distance.abs() {
            position_pt2 += if distance < 0 { -1 } else { 1 };
            if position_pt2 > names.len() as i32 {
                position_pt2 = 0;
            } else if position_pt2 < 0 {
                position_pt2 = names.len() as i32;
            }

            position_pt3 += if distance < 0 { -1 } else { 1 };
            if position_pt3 > names.len() as i32 - 1 {
                position_pt3 = 0;
            } else if position_pt3 < 0 {
                position_pt3 = names.len() as i32 - 1;
            }
        }

        names_pt3.swap(0, position_pt3 as usize);
    }

    (
        names[position_pt1 as usize],
        names[position_pt2 as usize],
        names_pt3[0],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let note = std::fs::read_to_string("./notes/part_1_example")
            .expect("Should be able to read the file");
        let (answer_pt1, answer_pt2, _) = solution(&note);
        assert_eq!(answer_pt1, "Fyrryn");
        assert_eq!(answer_pt2, "Elarzris");

        let note = std::fs::read_to_string("./notes/quest_1_pt3_example")
            .expect("Should be able to read the file");
        let (_, _, answer_pt3) = solution(&note);
        assert_eq!(answer_pt3, "Drakzyph");
    }
}
