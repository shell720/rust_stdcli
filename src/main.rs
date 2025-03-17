#[warn(unused_imports)]
use std::env;

fn main(){    
}

#[test]
fn args(){
    let args: Vec<String> = env::args().collect();

    println!("argc: {}", args.len());
    for (i, argv) in args.iter().enumerate(){
        println!("argv{}: {}", i, argv);
    }

    println!("Hello world");
}