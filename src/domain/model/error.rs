use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum DomainError {
    #[error("el título no puede estar vacío")]
    EmptyTitle,
}
