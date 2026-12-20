use crate::backend::parse_input;
use Chip_8::cpu::CPU;
use std::io::{self, Write};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use softbuffer::Surface;
use winit::application::ApplicationHandler;
use winit::event::{WindowEvent, KeyEvent};
use winit::event_loop::{self, ActiveEventLoop, EventLoop};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::window::{Window, WindowId};
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, Ordering};

// #[derive(Default)]
pub struct C8dbFrontend{
    window: Option<Rc<Window>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    cpu: CPU,
    //Time each instruction should take
    time_per_instruction: f64,
    last_instruction_time: Instant,
    last_draw: Instant,
    break_points: HashSet<usize>,
    //Check if we're in debugger mode or just running
    //We need arc atomic bool because our ctrl c thread can also flip it
    frozen: Arc<AtomicBool>,
}

impl C8dbFrontend{
    pub fn new(cpu: CPU, time_per_inst: f64) -> C8dbFrontend{
        C8dbFrontend{
            window: None,
            surface: None,
            cpu: cpu,
            time_per_instruction: time_per_inst,
            last_instruction_time: Instant::now(),
            last_draw: Instant::now(),
            break_points: HashSet::new(),
            frozen: Arc::new(AtomicBool::new(true)),
        }
    }

    fn draw_screen(&mut self){
        if let Some(surface) = &mut self.surface{
            let Ok(mut buffer) = surface.buffer_mut() else{
                eprintln!("surface.buffer_mut() fail");
                return;
            };
            for i in 0..buffer.len(){
              buffer[i] = match self.cpu.gfx[i]{
                    true => 0x00FFFFFF,
                    false => 0x00000000,
                }
            }
            // self.cpu.draw_screen_softbuffer(&mut buffer);

            if let Err(e) = buffer.present(){
                println!("Softbuffer buffer.present failed with error {e}");
            }
        }
    }
}

impl ApplicationHandler for C8dbFrontend{
    fn resumed(&mut self, event_loop: &ActiveEventLoop){
        if self.window.is_none(){
            let window_attributes = Window::default_attributes().with_title("Chip 8 Emulator");
            let window = event_loop.create_window(window_attributes).expect("Window creation failed");
            self.window = Some(Rc::new(window));

            // let Ok(ctx) = softbuffer::Context::new(self.window.clone()) else{
            // unwrap safe here since I just set it to Some()
            let Ok(ctx) = softbuffer::Context::new(self.window.as_ref().unwrap().clone()) else{
                println!("Softbuffer context creation fail");
                std::process::exit(1);
            };
            let Ok(mut surface) = softbuffer::Surface::new(&ctx, self.window.as_ref().unwrap().clone()) else{
                println!("Softbuffer surface creation fail");
                std::process::exit(1);
            };
            surface.resize(NonZeroU32::new(64).unwrap(), NonZeroU32::new(32).unwrap()).unwrap();
            // surface.resize(NonZeroU32::new(640).unwrap(), NonZeroU32::new(320).unwrap()).unwrap();
            self.surface = Some(surface);
        }
    }

    fn window_event(
            &mut self,
            event_loop: &ActiveEventLoop,
            window_id: WindowId,
            event: WindowEvent,
        ) {
        match event{
            WindowEvent::RedrawRequested => {
                self.draw_screen();
            }
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { device_id, event, is_synthetic } => {
                if let winit::keyboard::Key::Character(s) = event.key_without_modifiers(){
                    if let Some(c) = s.chars().next(){
                        //My key functions check, but I assume this saves some overhead
                        if self.cpu.valid_character(c){
                            match event.state{
                                winit::event::ElementState::Pressed => self.cpu.key_down(c),
                                winit::event::ElementState::Released => self.cpu.key_up(c),
                            }
                        }
                    }
                }
            }
            _ => {
                // println!("Event: {:?}", event);
            }
        }
    }

    //Need flag to check if we're frozen
    //This happens in three cases:
    //1. We hit a break point
    //2. We're in debugger mode and haven't hit continue
    //3. We hit ctrl c
    //Remember to draw the screen after each step when frozen
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if self.last_instruction_time.elapsed().as_secs_f64() >= self.time_per_instruction && !self.frozen.load(Ordering::Relaxed){
            if let Err(e) = self.cpu.emulate_cycle(){
                eprintln!("Emulate cycle threw error {e}");
                // println!("Program counter at line: {}", self.cpu.pc);
                std::process::exit(1);
            }
            if self.last_draw.elapsed().as_secs_f64() >= 1.0/60.0{
                if let Some(window) = &self.window && let Some(_) = &self.surface{
                    window.request_redraw();
                }
                self.last_draw = Instant::now();
            }
            self.last_instruction_time = Instant::now();
            if self.break_points.contains(&self.cpu.pc){
                self.frozen.store(true, Ordering::Relaxed);
                println!("Breakpoint at line {}", self.cpu.pc);
            }
        }
        else if self.frozen.load(Ordering::Relaxed){
            print!("(c8db) ");
            if let Err(e) = io::stdout().flush(){
                eprintln!("stdout error: {e}");
            }
            let mut input = String::new();
            io::stdin().read_line(&mut input).expect("Stdin failure");

            let tokens: Vec<&str> = input.split_whitespace().collect();
            parse_input(&tokens, &mut self.cpu, &mut self.break_points, &self.frozen);
            if let Some(window) = &self.window && let Some(_) = &self.surface{
                window.request_redraw();
            }
        }
    }
}


/*fn main(){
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
        // parse_input(&tokens, &mut c, &mut break_points);
    }
    
}*/
