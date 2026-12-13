use crate::error::error::ConnError;

use reqwest::{self, StatusCode};

//sending  url as a ref String
pub async fn request(url: &String, count: u64) -> Result<(), reqwest::Error> {
    //making request using reqwest with get keyword and pass the url
    for i in 1..=count {
        let response = reqwest::get(url).await?;
        let res_status = response.status();
        let body = response.text().await?;
        println!("\n------------------{i}-----------------\n");
        match res_status {
            StatusCode::OK => {
                println!("{body:?}")
            }
            _ => {
                println!(
                    "There is a error {0:?} and the status : {1:?}",
                    ConnError::BadReq,
                    res_status
                )
            }
        }
        println!("\n------------------{i}-----------------\n\n");
    }
    //response check
    Ok(())
}
