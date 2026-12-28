use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum DomainError {
    #[error("Title must be not empty")]
    EmptyTitle,

    #[error("Artist must be not empty")]
    EmptyArtist,

    #[error("Duration must be higher than 0")]
    InvalidDuration
}
