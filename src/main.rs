pub mod script {
    pub mod menu;
    pub mod script_req;
    pub mod usi;
}
pub mod error {
    pub mod error;
}

use script::script_req::request;
use script::usi::getin;
use std::error::Error;

use crate::script::menu::menu;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut def: u64 = 1;
    let mut loop_to_do = true;
    //assign gitin function to usrin to get the return value

    while loop_to_do {
        let selt: u8 = menu();
        match { selt } {
            1 => {
                let inval = getin(def);
                //going for loop to make request the number of time user want
                let _ = request(&inval.url, inval.count).await?;
            }

            2 => {
                def += 1;
                let inval = getin(def);
                let _ = request(&inval.url, inval.count).await;
            }
            3 => loop_to_do = false,

            _ => println!("Something went wrong..."),
        };
    }

    Ok(())
}
