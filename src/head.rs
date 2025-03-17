use std::{env, fs::File, io::{self, BufRead, BufReader}, process};

fn main(){
    let args:Vec<String> = env::args().collect();

    if args.len() < 2{
        eprintln!("Useage:{} n ¥n", args[0]);
        process::exit(1);
    }
    let n = args[1].parse().unwrap();
    if args.len() == 2{
        do_head(BufReader::new(io::stdin()), n);
    } else {
        for i in 2..args.len(){
            let file = match File::open(&args[i]){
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