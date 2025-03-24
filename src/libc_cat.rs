// libcを使ったシステムコールでの操作
// ！RustのRead, Writeはそのままでシステムコール呼び出し相当なので
// libcで書く必要はない；；；

use std::{env, os::raw::c_void};
use std::ffi::c_int;
use std::process;

use libc::{O_RDONLY, STDOUT_FILENO};
extern crate libc;

fn main() {
    let args: Vec<String> = env::args().collect();
    let argc = args.len();

    if argc<2 {
        eprintln!("{} file name not given", args[0]);
        process::exit(1);
    }
    for i in 1..argc{
        unsafe{
            do_cat(&args[i]);
        }
    }

    process::exit(0);
}

const BUFFER_SIZE:usize = 2048;

unsafe fn do_cat(file_path: &str){
    let file_pointer = file_path as *const str as *const i8; // 生ポインタへの型変換
    let fd: c_int;
    let mut buf: [char; BUFFER_SIZE] = ['a'; BUFFER_SIZE]; //バッファ、初期化よく分からず
    let mut n;

    fd = libc::open(file_pointer, O_RDONLY);

    if fd < 0 {
        die(file_path);
    }
    loop {
        n = libc::read(fd, buf.as_mut_ptr() as *mut c_void, BUFFER_SIZE);
    
        if n<0{
            die(file_path);
        }
        if n==0{
            break;
        }

        if libc::write(STDOUT_FILENO, buf.as_mut_ptr() as *mut c_void, n as usize)<0{
            die(file_path);
        }
    }

    if libc::close(fd) < 0 {
        die(file_path);
    }
}

fn die(file_path:& str) {
    eprintln!("{}", file_path);
    process::exit(1);
}