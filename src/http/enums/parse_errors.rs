use std::io;
use thiserror::Error;

use crate::http::enums::status_code::HttpStatus;

#[derive(Error, Debug)]
pub enum HttpParsingErrors {
    #[error("Invalid Request")]
    InvalidRequest,

    #[error("Invalid Path")]
    InvalidPath,

    #[error("Invalid Request Method")]
    InvalidRequestMethod,

    #[error("Invalid Header")]
    InvalidHeader,

    #[error("Invalid Request Line")]
    InvalidRequestLine,

    #[error("Invalid HTTP request body")]
    InvalidRequestBody,

    #[error("Conflicting Content-Length and Transfer-Encoding headers")]
    ConflictingBodyHeaders,

    #[error("Invalid query")]
    Invalidquery,

    #[error("Invalid query parameter")]
    Invalidqueryparameter,

    #[error("Failed To Parse")]
    FailToParse,

    #[error("Failed to read HTTP request")]
    Io(#[from] io::Error),
}

impl HttpParsingErrors {
    pub fn status_code(&self) -> HttpStatus {
        match self {
            Self::InvalidRequest
            | Self::InvalidRequestMethod
            | Self::InvalidHeader
            | Self::InvalidRequestLine
            | Self::InvalidRequestBody
            | Self::ConflictingBodyHeaders
            | Self::FailToParse
            | Self::Invalidqueryparameter
            | Self::Invalidquery
            | Self::InvalidPath => HttpStatus::BadRequest,

            Self::Io(_) => HttpStatus::InternalServerError,
        }
    }
}
