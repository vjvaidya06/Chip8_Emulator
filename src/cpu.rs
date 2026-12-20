mod constants;
mod operations;
mod stack;
mod timer;
mod key;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Write};
use simply_colored::*;

pub(super) enum BlockingState{
    NotBlocking,
    //Stores the register
    Blocking(u8),
    //stores the key pressed
    KeyDown(u8),
}

//Refactor later if needed
//Set things back to private at the end
#[allow(non_snake_case)]
pub struct CPU{
    memory: [u8;4096],
    registers: [u8;16],
    I: u16,
    pub pc: usize,
    stack: stack::Chip8Stack,
    pub keypad: [bool;16],
    pub gfx: [bool;64*32],
    legacy_mode: bool,
    wrapping: bool,
    odds: bool,
    delay_timer: timer::Chip8Timer,
    sound_timer: timer::Chip8Timer,
    //If blocking, set this to Some(register)
    //Register is the register the next key press will be stored in
    // blocking : Option<u8>,
    blocking : BlockingState,
    // on_char: u8,
    // off_char: u8,
    bindings: HashMap<char, usize>,
    pub draw: bool
}
impl Default for CPU{
    fn default() -> Self{
        Self::new(None)
    }
}
impl CPU{
    pub fn new(bindings: Option<HashMap<char, usize>>) -> CPU {
        let bindings = match bindings{
            Some(map) => map,
            None => {
                HashMap::from([
                ('1', 1),
                ('2', 2),
                ('a', 7),
                ('3', 3),
                ('4', 12),
                ('c', 11),
                ('q', 4),
                ('x', 0),
                ('v', 15),
                ('w', 5),
                ('d', 9),
                ('r', 13),
                ('e', 6),
                ('f', 14),
                ('s', 8),
                ('z', 10),
            ])
            }
        };
        let mut c = CPU {
            memory: [0;4096],
            registers: [0;16],
            I: 0,
            pc: 0x200,
            stack: stack::Chip8Stack::new(),
            keypad: [false;16],
            gfx: [false;64*32],
            legacy_mode: false,
            wrapping: false,
            odds: false,
            delay_timer: timer::Chip8Timer::new(None, 0.0),
            sound_timer: timer::Chip8Timer::new(None, 0.0),
            // blocking: None,
            blocking: BlockingState::NotBlocking,
            // on_char: 16,
            // off_char: 1,
            bindings,
            draw: false

        };
        for i in 0..80{
            c.memory[i] = constants::FONTSET[i];
        }
        c
    }
    //8XY6 and 8XYE can behave differently depending on the implementation
    pub fn toggle_legacy_mode(&mut self){
        self.legacy_mode = !self.legacy_mode;
        println!("Legacy Mode: {}", self.legacy_mode);
    }
    pub fn toggle_wrapping(&mut self){
        self.wrapping = !self.wrapping;
        println!("Wrapping: {}", self.wrapping);
    }
    //Some roms need to be able to jump to odd addresses apparently
    pub fn toggle_odds(&mut self){
        self.odds = !self.odds;
        println!("Allow odd memory addresses: {}", self.odds);
    }

    //How should the emulator behave when open fails?
    pub fn load_game(&mut self, path: &str) -> Result<(), std::io::Error>{
        let mut file = File::open(path)?;
        let _ = file.read(&mut self.memory[512..])?;
        Ok(())
    }
    #[allow(dead_code)]
    pub fn draw_screen(&self){
        // println!("{}", "-".repeat(64));
        println!("{}", "-".repeat(128));
        for i in 0..32{
            print!("|");
            for j in 0..64{
                match self.gfx[(64*i)+j]{
                    // true => print!("\033[97m██\033[0m"),
                    true => print!("\x1b[97m██\x1b[0m"),
                    // false => print!("\033[30m██\033[0m")
                    false => print!("\x1b[30m██\x1b[0m")
                }
            }
            println!("|");
        }
        // println!("{}", "-".repeat(64));
        println!("{}", "-".repeat(128));
        if let Err(e) = io::stdout().flush(){
            println!("Stdout flush threw error {e}");
        }
    }
    pub fn decrement_timers(&mut self){
        self.delay_timer.update();
        if self.sound_timer.update(){
            std::thread::spawn(move || {
                if let Err(e) = actually_beep::beep_with_hz_and_millis(440, 75){
                    eprintln!("Beep threw error {e}");
                }
            });
        }
    }
    pub fn valid_character(&self, key: char) -> bool{
        self.bindings.contains_key(&key)
    }
    pub fn key_down(&mut self, key: char){
        if self.bindings.contains_key(&key){
            self.keypad[self.bindings[&key]] = true;
        }
    }
    pub fn key_up(&mut self, key: char){
        if self.bindings.contains_key(&key){
            self.keypad[self.bindings[&key]] = false;
        }
    }
    pub fn emulate_cycle(&mut self) -> Result<(), CpuError>{
        if self.draw{
            //This breaks c8db
            // self.draw_screen(false);
            //Until I have real graphics, just let main/c8db handle it
            //Make the draw flag public
            self.draw = false;
        }
        match self.blocking{
            BlockingState::NotBlocking => operations::perform_op(self)?,
            BlockingState::Blocking(reg) => {
                // println!("Register {reg}");
                for (idx, key) in self.keypad.iter().enumerate(){
                    if *key{
                        self.registers[reg as usize] = idx as u8;
                        self.blocking = BlockingState::KeyDown(idx as u8);
                        break;
                    }
                }
            }
            BlockingState::KeyDown(key) => {
                if !self.keypad[key as usize]{
                    self.blocking = BlockingState::NotBlocking;
                }
            }
        }
        self.decrement_timers();
        Ok(())
    }
    pub fn reset_keys(&mut self){
        self.keypad.fill(false);
    }
    //Below are all debug functions meant to be used with c8db
    #[allow(dead_code)]
    pub fn toggle_key(&mut self, key: u8){
        if key > 15{
            println!("Key must be between 0 and 15");
            return;
        }
        self.keypad[key as usize] = !self.keypad[key as usize];
    }
    #[allow(dead_code)]
    pub fn print_all_reg(&self){
        for (i, val) in self.registers.iter().enumerate(){
            println!("V{i}: {val} or 0x{:02X}", val);
        }
        println!("I: {} or 0x{:03X}", self.I, self.I);
    }
    #[allow(dead_code)]
    pub fn print_i_reg(&self){
        println!("I: {} or 0x{:03X}", self.I, self.I);
    }
    #[allow(dead_code)]
    pub fn print_reg(&self, regnum: usize){
        if regnum > 15{
            println!("Register {regnum} doesn't exist. Please specify a number from 0 to 15");
            return;
        }
        println!("V{regnum}: {} or 0x{:02X}", self.registers[regnum], self.registers[regnum]);
    }
    #[allow(dead_code)]
    pub fn disassemble(&self, st: Option<usize>, lines: usize){
        let start = match self.pc{
            x if x >= 0x200 => st.unwrap_or(std::cmp::max(0x200, self.pc - 8)),
            x if x < 0x008 => st.unwrap_or(0x000),
            _ => st.unwrap_or(self.pc - 8)
        };
        if start > 4095{
            println!("Starting line too big, memory ends at 4095");
            return;
        }
        if start % 2 != 0{
            println!("Can't start on an odd number");
            return;
        }
        
        let lines = std::cmp::min(lines*2, (4096-start)*2);
        for i in (0..lines).step_by(2){
            if self.pc == start+i{
                print!("=> ");
            }
            else{
                print!("   ");
            }
            println!("{BLUE}0x{:04X}{WHITE}:    {RED}0x{:04X}{RESET}", start+i, operations::decode_op(self.memory[start+i], self.memory[start+i+1]));
        }
    }
    #[allow(dead_code)]
    pub fn print_stack(&self){
        self.stack.print_stack();
    }
    #[allow(dead_code)]
    pub fn print_keypad(&self, keynum: Option<u8>){
        match keynum{
            None => {
                println!("Current Keypad status:");
                for (i, key) in self.keypad.iter().enumerate(){
                    println!("Key {i}: {key}");
                }
            }
            Some(key) if key > 15 => println!("Please include a number from 0 to 15"),
            Some(key) => println!("Key {key}: {}", self.keypad[key as usize])
        }
    }
}

#[derive(Debug)]
pub enum CpuError {
    /// The Program Counter reached an address outside valid memory bounds.
    ProgramCounterOutOfBounds { pc: usize, max_memory: usize },
    /// The Program Counter reached odd address in memory
    ProgramCounterInvalidLocation(usize),
    /// The opcode fetched from memory is not a recognized Chip-8 instruction.
    UnknownOpcode(u16),
    /// The stack pointer overflowed or underflowed.
    StackUnderflowError,

    StackOverflowError,
    OutofBoundsAccess
}

impl std::fmt::Display for CpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CpuError::ProgramCounterOutOfBounds { pc, max_memory } => {
                write!(f, "CPU Error: Program Counter (0x{:04X}) went out of bounds (Max: 0x{:04X})", pc, max_memory)
            }
            CpuError::ProgramCounterInvalidLocation(pc) => {
                write!(f, "CPU Error: Program Counter (0x{:04X}) located at the middle of an instruction (odd index in memory)", pc)
            }
            CpuError::UnknownOpcode(op) => write!(f, "CPU Error: Unknown opcode 0x{:04X}", op),
            //CpuError::StackError(msg) => write!(f, "CPU Error: Stack error: {}", msg),
            CpuError::StackOverflowError => write!(f, "Stack overflow error, the Chip 8 stack only allows up to 12 levels of nesting"),
            CpuError::StackUnderflowError => write!(f, "Stack undeflow error, there's nothing currently on the stack"),
            CpuError::OutofBoundsAccess => write!(f, "Out of bounds access attempted")
        }
    }
}

impl std::error::Error for CpuError {}
