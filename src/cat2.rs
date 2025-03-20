use std::env;
use std::io::{BufRead, BufReader};
use std::fs::File;

fn main(){
    let args:Vec<String> = env::args().collect();
    let argc = args.len();

    // file descriptorの取り扱いは、File構造体
    // File構造体は、ファイルディスクリプタのラッパー
    for i in 1..argc{
        //let path = Path::new(&args[i]);

        let file = match File::open(&args[i]){
            Ok(f) => f,
            Err(reason) => panic!("Cloud not open file :{}", reason),
        };

        let mut s = String::new();
        let mut reader = BufReader::new(file);
        while reader.read_line(&mut s).unwrap() > 0{
            print!("{}", s);
            println!("{:?}", reader);
            s.clear();
            //println!("{:?}", reader); bufをclearしても前後の変化はなし
        }
    }
}