use std::{env, fs::remove_file, path::Path, process};

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() < 2{
        eprintln!("{}: wrong args", args[0]);
        process::exit(1);
    }

    match remove_file(Path::new(&args[1])) {
        Ok(_) => println!("success rm"),
        Err(e) => eprintln!("Error:{}", e),
    }
}