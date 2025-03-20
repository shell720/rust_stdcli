use std::{env, fs::metadata, path::Path, process};

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() < 2{
        eprintln!("{}: wrong args", args[0]);
        process::exit(1);
    }

    match metadata(Path::new(&args[1])) {
        Ok(t) => println!("{:?}", t),
        Err(e) => eprintln!("Error:{}", e),
    }
}