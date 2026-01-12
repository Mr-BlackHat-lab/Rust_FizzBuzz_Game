
use std::io;
use rand::Rng;

fn main() {
    let random = random_number();
    let fizz_value = fizz_buzz(random);

    println!("This is FizzBuzz:-");
    println!(
        "Rules :-\n 1. If the given number is divisible by 3 and 5 you should say 'FizzBuzz'\n 2. If the number is divisible by 3 only then 'Fizz'\n 3. If the number is divisible by 5 then say 'Buzz'\n 4. If its not divisible by any, say the number"
    );

    println!("So here you go, number is:\n{random}");
    println!("Enter your answer:");

    let answer = take_input();

    if fizz_value != 0 {
        let tocheck = fizz_match(fizz_value);
        if answer == tocheck {
            println!("Congratulations! Your answer is correct 🎉");
        } else {
            println!("Ohh Noob! Your answer is wrong 😄");
            println!("Correct answer is {}", tocheck);
        }
    } else {
        match answer.parse::<u8>() {
            Ok(newnum) => {
                if newnum == random {
                    println!("Congratulations! Your answer is correct 🎉");
                } else {
                    println!("Ohh Noob! Your answer is wrong 😄");
                    println!("Correct answer is {}", random);
                }
            }
            Err(_) => {
                println!("Invalid input ❌");
                println!("Correct answer is {}", random);
            }
        }
    }

}

fn take_input() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line!");

    input.trim().to_string()
}

fn random_number() -> u8 {
    let mut rng = rand::rng();
    rng.random_range(1..100)
}

fn fizz_buzz(num: u8) -> u8 {
    if num % 3 == 0 && num % 5 == 0 {
        1
    } else if num % 3 == 0 {
        2
    } else if num % 5 == 0 {
        3
    } else {
        0
    }
}

fn fizz_match(num: u8) -> String {
    match num {
        1 => "FizzBuzz".to_string(),
        2 => "Fizz".to_string(),
        3 => "Buzz".to_string(),
        _ => "error".to_string(),
    }
}
