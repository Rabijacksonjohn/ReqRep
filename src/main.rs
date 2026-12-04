pub mod script {
    pub mod script_req;
    pub mod usi;
}
use script::script_req::request;
use script::usi::getin;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {

    let usrin = getin();
    
    for i in 1..=1  {
        let req = request(&usrin).await?;
        println!("{req:?}");
        println!("{i}")
    }
    Ok(())
}
