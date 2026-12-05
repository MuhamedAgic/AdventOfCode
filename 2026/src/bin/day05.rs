use aoc::*;

use crate::InstructionType::{Bksp, Division, Multiplication, Number, Replace};

use itertools::Itertools;
use std::collections::HashSet;

const DAY: u8 = 5;

enum InstructionType {
    Number(String),
    Multiplication(String),
    Division(String),
    Replace(String),
    ToOctalRepr(String),
    Bksp(String)
}

fn get_instructions(line: &str) -> Vec<String> {
    let mut instructions: Vec<String> = Vec::new();
    let mut grab_chars = false;
    let mut curr_instruction = String::from("");
    for c in line.chars() {
        if c == '[' {
            grab_chars = true;
            continue;
        }
        if c == ']' {
            grab_chars = false;
            instructions.push(curr_instruction);
            curr_instruction = String::from("");
            continue;
        }
        if grab_chars {
            curr_instruction += String::from(c).as_str();
        }
    }
    // println!("{:?}", instructions);
    instructions
}

fn to_instruction_type(instruction: &str) -> InstructionType{
    if instruction.contains('*') {
        return InstructionType::Multiplication(instruction.to_string());
    } else if instruction.contains('/') {
        return InstructionType::Division(instruction.to_string());
    } else if instruction.contains("->") {
        return InstructionType::Replace(instruction.to_string());
    } else if instruction.contains("oct") {
        return InstructionType::ToOctalRepr(instruction.to_string());
    } else if instruction.contains("bksp") {
        return InstructionType::Bksp(instruction.to_string());
    } else {
        return InstructionType::Number(instruction.to_string());
    }
}

fn apply_instruction(input: String, instruction_type: &InstructionType) -> String {
    match instruction_type {
        InstructionType::Number(instruction) => {
            if input == "0" {
                return String::from(instruction); // i.e. 0 -> 9
            }
            return input + instruction; // i.e. 9 -> 99
            
        },
        InstructionType::Multiplication(instruction) => {
            if input == "0" {
                return input;
            }
            return format!("{}", input.parse::<i32>().unwrap() * instruction.replace("*","").parse::<i32>().unwrap());
            
        },
        InstructionType::Division(instruction) => {
            // TODO check if its floorded automaticly
            if input == "0" {
                return input;
            }
            return format!("{}", input.parse::<i32>().unwrap() / instruction.replace("/","").parse::<i32>().unwrap());
            
        },
        InstructionType::Replace(instruction) => {
            let from_to: Vec<&str> = instruction.split("->").collect();
            return input.replace(from_to[0], from_to[1]);
        },
        InstructionType::ToOctalRepr(instruction) => {
            return format!("{:o}", input.parse::<i32>().unwrap()); // handy rust octal {:o} notation
        },
        InstructionType::Bksp(instruction) => {
            if input.len() == 1 {
                return String::from("0");
            } else {
                input[0..input.len() - 1].to_string() // remove right most digit
            }
        },
        _ => String::from("impossible")
    }
}

fn part_one(input: &str) -> u64 {
    let mut distinct_numbers = HashSet::new();
    for line in input.lines() {
        let instructions: Vec<InstructionType> = get_instructions(line)
        .into_iter()
        .map(|instruction| to_instruction_type(instruction.as_str()))
        .collect();

        for combo in instructions.iter().combinations_with_replacement(3) { // handy!
            for permutation in combo.iter().permutations(3) { // double handy!
                let mut curr_value: String = String::from("0");
                for instruction in permutation {
                    curr_value = apply_instruction(curr_value, instruction);
                    distinct_numbers.insert(curr_value.clone());
                }
            }
        }
    }

    println!("{:?}", distinct_numbers);

    distinct_numbers
    .iter()
    .map(|num| num.parse::<u64>().unwrap())
    .sum()
}

fn part_two(input: &str) -> u64 {
    todo!()
}

fn main() {
    // let input = read_example(DAY);
    let input = read_input(DAY);
    run("Part one", || part_one(&input));
    run("Part two", || part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text into example_input/dayXX.txt and
    // replace the 0s with the answers given there.
    // If part two has its own example, use read_example_n(DAY, 2).

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(&read_example(DAY)), 0);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(&read_example(DAY)), 0);
    }
}
