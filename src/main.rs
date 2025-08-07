use std::fs::File;

fn main() {
    println!("Hello, world!");
    let x = File::create(".gitignore");
    println!("{:?}",x)
}
