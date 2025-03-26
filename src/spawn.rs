use std::{env, process};
use std::ffi::c_int;

use libc::{execl, fork, waitpid, WEXITSTATUS, WIFEXITED, WIFSIGNALED, WTERMSIG};
extern crate libc;

fn main(){
    let args: Vec<String> = env::args().collect();
    let argc = args.len();

    if argc<3 {
        eprintln!("Usage: {} <command> <arg> ", args[0]);
        process::exit(1);
    }
    let pid;
    unsafe{
        pid = fork();
    }
    if pid < 0{
        eprintln!("fork(2) failed");
        process::exit(1);
    }

    unsafe{
        if pid == 0{
            execl(&args[1] as &str as *const str as *const i8, 
                &args[1] as &str as *const str as *const i8,
                &args[2] as &str as *const str as *const i8);
            eprintln!("{}", args[1]);
            process::exit(1);
        } else {
            let mut status = 42;
            waitpid(pid, &mut status as *mut i32, 0);
            println!("child PID={} Finished", pid);
            if WIFEXITED(status){
                println!("exit, status={}", WEXITSTATUS(status));
            } else if WIFSIGNALED(status){
                println!("signal, sig={}", WTERMSIG(status));
            }else{
                println!("Abnormal EXIT");
            }

            process::exit(0);
        }
    }
}