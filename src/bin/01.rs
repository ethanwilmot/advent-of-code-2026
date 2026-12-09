use std::io::prelude::*;
use std::fs::File;
use std::fs::read_to_string;
use std::io;

fn main() {
    let mut input = read_to_string("../../iputs/01.txt");
    let mut currentInt: i32;

    let mut seenNums: Vec<i32> = Vec::new();

    for mut item in input {
        currentInt = item.clone().parse::<i32>().expect("failed");


        

    }
}
