use std::io::{self, Write};

pub struct Inval{
    pub url:String,
    pub count:u64
}

pub fn getin() -> Inval {
    //output and input value in same line
    let mut url = String::new();
    print!("Enter your URL : ");
    io::stdout().flush().unwrap();

    //get input from user and assi to url
    io::stdin().read_line(&mut url).unwrap();
    url = url.trim().to_string();

    //output and input value in same line
    let mut count = String::new();
    print!("Enter your number for request : ");
    io::stdout().flush().unwrap();

    //get input from user and assi to url
    io::stdin().read_line(&mut count).unwrap();
    let count = count.trim().parse().unwrap();

    let new_valu = Inval{
        url:url,
        count:count
    };

    new_valu
}
