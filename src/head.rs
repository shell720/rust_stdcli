use std::{fs::File, io::{self, BufRead, BufReader}, process};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(about)]
struct Args{
    filepath: Vec<String>,

    #[arg(short, long)]
    nlines: i32,
}

fn main(){
    let args = Args::parse();

    //println!("{:?}", args);
    let n = args.nlines;
    if args.filepath.len() == 0{
        do_head(BufReader::new(io::stdin()), n);
    } else {
        for f in args.filepath {
            let file = match File::open(&f){
                Ok(f) => f,
                Err(why) => panic!("Couldnot open file: {}", why),
            };
            do_head(BufReader::new(file), n);
        }
    }
    process::exit(0);
}

fn do_head<T: BufRead>(mut reader: T ,mut nlines: i32){
    let mut buf = String::new();
    
    if nlines<=0 {
        return;
    }
    while reader.read_line(&mut buf).unwrap() > 0{
        print!("{}", buf);
        buf.clear();
        nlines -= 1;
        if nlines <= 0{
            break;
        }
    }
}