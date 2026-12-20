mod frontend;
mod backend;

use std::process::ExitCode;
use winit::event_loop::{EventLoop, ControlFlow};
use frontend::C8dbFrontend;
use Chip_8::CPU;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

fn main() -> ExitCode{
    let bindings = Chip_8::keybindings::get_keybindings();
    
    let cpu = CPU::new(bindings);
    let Ok(event_loop) = EventLoop::new() else{
        eprintln!("Error creating event loop");
        return ExitCode::from(1);
    };
    let frozen_flag = Arc::new(AtomicBool::new(true));
    let ctrlc_clone = frozen_flag.clone();
    ctrlc::set_handler(move || {
        ctrlc_clone.store(true, Ordering::Relaxed);
    }).expect("Error setting Ctrl-C handler");

    event_loop.set_control_flow(ControlFlow::Poll);

    // let mut winit_app = Chip8Frontend::new(cpu, 0.0015);
    // let mut winit_app = Chip8Frontend::new(cpu, 1.0/instructions_per_second);
    let mut winit_app = C8dbFrontend::new(cpu, 1.0/700.0, frozen_flag);

    if let Err(e) = event_loop.run_app(&mut winit_app){
        eprintln!("Event loop threw error: {e}");
    }

    ExitCode::from(0)
}
