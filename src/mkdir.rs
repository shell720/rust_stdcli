use std::{env, fs::create_dir, process, path};

fn main(){
    let args: Vec<String> = env::args().collect();
    if args.len() < 2{
        eprintln!("{}: no args", args[0]);
        process::exit(1);
    }

    create_dir(path::Path::new(&args[1])).unwrap();
}