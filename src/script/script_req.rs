use reqwest;


pub async fn request(url:&String) -> Result<(),reqwest::Error>{
    let response = reqwest::get(url).await?.text().await?;
    println!("{response}");
    Ok(())
}