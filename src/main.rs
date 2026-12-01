// use std::io;
use std::env;
use std::process;

fn main() {
    println!("PortWho");

    let args : Vec<String> = env::args().collect();
    // dbg!(&args);

    let port = &args[1];
 
    // match port.parse::<i32>() {
    //     Ok(_) => println!("Ok"),
    //     Err(e) => println!("{e} not a valid port"),
    // }

    // 1024 a 49151

    let is_num = port.parse::<i32>().is_ok();
    if !is_num {
        eprintln!("{port} is not a valid port");
        process::exit(1);
    }

    let p: i32 = port.parse().unwrap();
    if p < 1024 || p > 49151 {
        eprintln!("{p} is not a valid port");
        process::exit(1);
    }


    println!("port: {p}");
}
