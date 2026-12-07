// use crate::error::error::IntError;
use std::io::{self, Write};

pub fn menu() -> u8 {
    let mut scr_or_req = String::new();

    println!("------------Main menu-------------");
    println!("1. Web Scraper");
    println!("2. Request Repeter");
    println!("3. Exit");

    //Geting input from the user for usecase
    print!("Enter the number that you want to access : ");
    io::stdout().flush().unwrap();

    //type conversion of the value
    io::stdin().read_line(&mut scr_or_req).unwrap();
    let selt = scr_or_req.trim().parse::<u8>().expect("NaN");
    selt
}
