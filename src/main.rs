pub mod script {
    pub mod script_req;
}
use script::script_req::request;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    for i in 1..=1  {
        let req = request().await?;
        println!("{req:?}");
        println!("{i}")
    }
    Ok(())
}
