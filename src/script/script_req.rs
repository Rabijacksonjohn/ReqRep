use reqwest;

//sending  url as a ref String 
pub async fn request(url:&String, count:u64) -> Result<(),reqwest::Error>{

    //making request using reqwest with get keyword and pass the url
    for i in 1..=count {
        let response = reqwest::get(url).await?.text().await?;
        println!("------------------{i}-----------------");
        println!(" ");
        println!("{response}");
        println!(" ");
        println!("------------------{i}-----------------");
        println!(" ");
        println!(" ");
        
    }
    //response check
    Ok(())
}