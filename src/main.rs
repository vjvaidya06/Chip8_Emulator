mod cpu;
mod keybindings;
mod winit_handler;
use std::process::ExitCode;
use winit::event_loop::{EventLoop, ControlFlow};
// use winit::raw_window_handle::HasRawDisplayHandle;
use winit::raw_window_handle::HasDisplayHandle;
use winit_handler::Chip8Frontend;
use cpu::CPU;

fn main() -> ExitCode{
    let bindings = keybindings::get_keybindings();

    let mut cpu = CPU::new(bindings);

    //TODO: Make more efficient
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|s| s == "-l") || args.iter().any(|s| s == "--legacy"){
        cpu.toggle_legacy_mode();
    }
    if args.iter().any(|s| s == "-w") || args.iter().any(|s| s == "--wrapping"){
        cpu.toggle_wrapping();
    }
    if args.iter().any(|s| s == "-o") || args.iter().any(|s| s == "--odds"){
        cpu.toggle_odds();
    }
    let instructions_per_second = match args.iter().position(|s| s == "--instructions"){
        None => 700.0,
        Some(location) => match args.get(location+1){
            None => {
                println!("Instructions flag provided without number. Defaulting to 700.");
                700.0
            }
            Some(num) => match num.parse::<f64>(){
                Ok(n) if n > 0.0 => n,
                Ok(_) => {
                    println!("Instructions per second must be greater than 0. Defaulting to 700.");
                    700.0
                }
                Err(e) => {
                    println!("Error parsing instructions per second number, threw error {e}. Defaulting to 700.");
                    700.0
                }
            }
        }
    };
    if args.len() < 2{
        println!("Please include the program in the args");
        return ExitCode::from(1);
    }
    println!("Loading game {}", &args[args.len()-1]);
    if let Err(e) = cpu.load_game(&args[args.len()-1]){
        eprintln!("Error loading file, threw error {e}");
        return ExitCode::from(1);
    }

    let Ok(event_loop) = EventLoop::new() else{
        eprintln!("Error creating event loop");
        return ExitCode::from(1);
    };

    event_loop.set_control_flow(ControlFlow::Poll);

    // let mut winit_app = Chip8Frontend::new(cpu, 0.0015);
    let mut winit_app = Chip8Frontend::new(cpu, 1.0/instructions_per_second);

    if let Err(e) = event_loop.run_app(&mut winit_app){
        eprintln!("Event loop threw error: {e}");
    }

    ExitCode::from(0)
}
