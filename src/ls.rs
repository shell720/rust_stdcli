use std::{env, fs, path::Path, process};

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() < 2{
        eprintln!("{}: no args", args[0]);
        process::exit(1);
    }

    for i in 1..args.len(){
        do_ls(Path::new(&args[i]));
    }
}

fn do_ls(dir:&Path){
    if !dir.is_dir(){
        eprintln!("ERROR");
        process::exit(1);
    }

    for dir_entry in fs::read_dir(dir).unwrap(){
        println!("{:?}", dir_entry.unwrap().path());
    }
}