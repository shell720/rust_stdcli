use std::{env, fs::remove_dir, path, process};

fn main(){
    let args: Vec<String> = env::args().collect();
    if args.len() < 2{
        eprintln!("{}: no args", args[0]);
        process::exit(1);
    }

    remove_dir(path::Path::new(&args[1])).unwrap();
}