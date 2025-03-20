use std::{env, fs::hard_link, path::Path, process};

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() < 3{
        eprintln!("{}: wrong args", args[0]);
        process::exit(1);
    }

    match hard_link(Path::new(&args[1]), Path::new(&args[2])) {
        Ok(_) => println!("create ln"),
        Err(e) => eprintln!("Error:{}", e),
    }
}