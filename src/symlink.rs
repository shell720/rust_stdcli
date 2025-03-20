use std::{env, path::Path, process};
use std::os::unix::fs;

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() < 3{
        eprintln!("{}: wrong args", args[0]);
        process::exit(1);
    }

    match fs::symlink(Path::new(&args[1]), Path::new(&args[2])) {
        Ok(_) => println!("create ln"),
        Err(e) => eprintln!("Error:{}", e),
    }
}