use crate::error::error::ConnError;

use reqwest::{self, StatusCode};

//sending  url as a ref String
pub async fn request(url: &String, count: u64) -> Result<(), reqwest::Error> {
    //making request using reqwest with get keyword and pass the url
    for i in 1..=count {
        let response = reqwest::get(url).await?;
        let res_status = response.status();
        println!("------------------{i}-----------------");
        println!(" ");
        match res_status {
            StatusCode::OK => {
                println!("{response:?}")
            }
            _ => {
                println!(
                    "There is a error {0:?} and the status : {1:?}",
                    ConnError::BadReq,
                    res_status
                )
            }
        }
        println!(" ");
        println!("------------------{i}-----------------");
        println!(" ");
        println!(" ");
    }
    //response check
    Ok(())
}
