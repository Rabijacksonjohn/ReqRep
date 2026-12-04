pub mod script {
    pub mod script_req;
    pub mod usi;
}
use script::script_req::request;
use script::usi::getin;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    //assign gitin function to usrin to get the return value
    let inval = getin();

    //going for loop to make request the number of time user want
    request(&inval.url, inval.count).await?;
    Ok(())
}
