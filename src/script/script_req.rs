use crate::error::error::ConnError;

use reqwest;

//sending  url as a ref String
pub async fn request(url: &String, count: u64) -> Result<(), ConnError> {
    //making request using reqwest with get keyword and pass the url
    for i in 1..=count {
        let response = reqwest::get(url).await;
        println!("------------------{i}-----------------");
        println!(" ");
        match response {
            Ok(res) => {
                println!("{res:?}")
            }
            Err(_) => {
                println!("There is and error {:?}", ConnError::BadReq)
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
