use thiserror::Error;


#[non_exhaustive]
#[derive(Debug, Error)]
pub enum ConnError {
    #[error("Request failed..")]
    BadReq,
}

#[non_exhaustive]
#[derive(Debug,Error)]
pub enum IntError {
    #[error("Not a number")]
    NaN
}