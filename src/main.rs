use std::io::{self, Write};
use std::env;
use std::process;

fn clear_screen() {
    print!("\x1B[2J\x1B[H");
    io::stdout().flush().unwrap();
}

fn main() {
    // clear_screen();
    // println!("PortWho");

    let args : Vec<String> = env::args().collect();

    let port: u16 = match args.get(1).and_then(|s| s.parse().ok()) {
        Some(p) => p,
        None => {
            eprintln!("Usage: {} port", args[0]);
            process::exit(1);
        }
    };

    let all = match listeners::get_all() {
        Ok(all) => all,
        Err(e) => {
            eprintln!("lookup failed: {e}");
            process::exit(1);
        }
    };
 
    let mut found = false;
    for l in all.iter().filter(|l| l.socket.port() == port) {
        println!("port {port}: {} (PID: {})", l.process.name, l.process.pid);
        found = true;
    }


    if !found {
        println!("No process is running on port {port}");
        process::exit(1);
    }

}
