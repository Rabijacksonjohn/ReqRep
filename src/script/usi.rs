use std::io::{self, Write};

pub fn getin() -> String{
    //decl variable for url
    let mut url = String::new();

    //output and input value in same line
    print!("Enter your URL : ");
    io::stdout().flush().unwrap();
    

    //get input from user and assi to url
    io::stdin().read_line(&mut url).unwrap();

    url
}