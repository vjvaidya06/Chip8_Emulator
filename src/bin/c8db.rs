mod c8db_backend;

use c8db_backend::parse_input;
use Chip_8::cpu::CPU;
use std::io::{self, Write};
use std::collections::HashSet;


fn main(){
    let mut c = CPU::new(None);
    //println!("Hello world");
    let mut input = String::new();
    let mut break_points:HashSet<usize> = HashSet::new();
    loop{
        input.clear();
        print!("(c8db) ");
        if let Err(e) = io::stdout().flush(){
            eprintln!("stdout error: {e}");
        }
        io::stdin().read_line(&mut input).expect("Stdin failure");
        let tokens: Vec<&str> = input.split_whitespace().collect();
        parse_input(&tokens, &mut c, &mut break_points);
    }
}
