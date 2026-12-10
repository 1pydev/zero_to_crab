




use std::io;
use std::io::{BufWriter, Write, BufRead};



fn main() {
    // let mut input = String::new();
    // io::stdin()
    //     .read_line(&mut input)
    //     .expect("Xatolik read line da");
    // println!("Input text {input}");
    let mut out = BufWriter::new(io::stdout().lock());
    for i in 0..10_000 {
        write!(out, "qator {i}").unwrap();
    }
    

}
