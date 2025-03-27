use std::{env, io::{BufRead, BufReader}, net::{TcpStream, ToSocketAddrs}, process};
use anyhow::Result;

fn main(){
    let args:Vec<String> = env::args().collect();

    let mut hostname = "localhost";
    if 1 < args.len() {
        hostname = &args[1];
    }

    let mut  sock = open_connection(hostname, "13").unwrap();
    //let reader = BufReader::new(sock);
    let mut s = String::new();
    sock.read_line(&mut s).unwrap();


    print!("{}", s);
}

fn open_connection(hostname: &str, service: &str) -> Result<BufReader<TcpStream>, anyhow::Error>{
    let name = hostname.to_string() + ":" + service;
    let mut addr_iter = name.to_socket_addrs().unwrap();
    
    let addr = if let Some(a) = addr_iter.next(){
        a
    }else {
        eprintln!("Invalid Hostname:Port");
        process::exit(1);
    };
    


    let stream = TcpStream::connect(addr)?;
    Ok(BufReader::new(stream))
}
