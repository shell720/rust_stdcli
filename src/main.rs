use std::env;

fn main(){
    let args: Vec<String> = env::args().collect();

    println!("argc: {}", args.len());
    for (i, argv) in args.iter().enumerate(){
        println!("argv{}: {}", i, argv);
    }

    println!("Hello world");
}