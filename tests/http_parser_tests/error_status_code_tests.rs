use relay_web_server::http::enums::{HttpParseError, HttpStatus};
use std::io;

#[cfg(test)]
mod tests_error_status_code {
    use super::*;

    #[test]
    fn test_client_errors_map_to_bad_request() {
        let client_errors = [
            HttpParseError::InvalidRequest,
            HttpParseError::InvalidRequestMethod,
            HttpParseError::InvalidHeader,
            HttpParseError::InvalidRequestLine,
            HttpParseError::InvalidRequestBody,
            HttpParseError::ConflictingBodyHeaders,
            HttpParseError::FailToParse,
            HttpParseError::InvalidQueryParameter,
            HttpParseError::InvalidQuery,
            HttpParseError::InvalidPath,
        ];

        for error in client_errors {
            assert_eq!(error.status_code(), HttpStatus::BadRequest);
        }
    }

    #[test]
    fn test_io_error_maps_to_internal_server_error() {
        let error = HttpParseError::Io(io::Error::new(io::ErrorKind::UnexpectedEof, "eof"));

        assert_eq!(error.status_code(), HttpStatus::InternalServerError);
    }
}
