use reqwest;


pub async fn request() -> Result<(),reqwest::Error>{
    let response = reqwest::get("https://github.com/NationalSecurityAgency/ghidra").await?.text().await?;
    println!("{response}");
    Ok(())
}