use crate::http::enums::status_code::HttpStatus;
use std::fmt;

pub struct HttpError {
    pub status: HttpStatus,
    pub message: String,
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl HttpError {
    pub fn new(status: HttpStatus, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    pub fn context(self, message: impl Into<String>) -> Self {
        Self {
            status: self.status,
            message: format!("{}: {}", message.into(), self.message),
        }
    }
}
