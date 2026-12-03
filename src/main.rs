// use std::io;
use std::env;
use std::process;

fn main() {
    println!("PortWho");

    let args : Vec<String> = env::args().collect();
    // dbg!(&args);

    let port_args = &args[1];
 
    // match port.parse::<i32>() {
    //     Ok(_) => println!("Ok"),
    //     Err(e) => println!("{e} not a valid port"),
    // }

    // 1024 a 49151

    let is_num = port_args.parse::<i32>().is_ok();
    if !is_num {
        eprintln!("{port_args} is not a valid port");
        process::exit(1);
    }

    let port: u16 = port_args.parse().unwrap();
    if port < 1024 || port > 49151 {
        eprintln!("{port} is not a valid port");
        process::exit(1);
    }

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
