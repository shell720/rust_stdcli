use std::{env, io::{self, BufRead, BufReader}, process};

fn main(){
    let args:Vec<String> = env::args().collect();

    if args.len() < 2{
        eprintln!("Useage:{} n ¥n", args[0]);
        process::exit(1);
    }

    do_head(BufReader::new(io::stdin()), args[1].parse().unwrap());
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