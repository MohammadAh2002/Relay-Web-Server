use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::enums::status_code::HttpStatus;
use std::io;

#[cfg(test)]
mod tests_error_status_code {
    use super::*;

    #[test]
    fn test_client_errors_map_to_bad_request() {
        let client_errors = [
            HttpParsingErrors::InvalidRequest,
            HttpParsingErrors::InvalidRequestMethod,
            HttpParsingErrors::InvalidHeader,
            HttpParsingErrors::InvalidRequestLine,
            HttpParsingErrors::InvalidRequestBody,
            HttpParsingErrors::ConflictingBodyHeaders,
            HttpParsingErrors::FailToParse,
            HttpParsingErrors::Invalidqueryparameter,
            HttpParsingErrors::Invalidquery,
            HttpParsingErrors::InvalidPath,
        ];

        for error in client_errors {
            assert_eq!(error.status_code(), HttpStatus::BadRequest);
        }
    }

    #[test]
    fn test_io_error_maps_to_internal_server_error() {
        let error = HttpParsingErrors::Io(io::Error::new(io::ErrorKind::UnexpectedEof, "eof"));

        assert_eq!(error.status_code(), HttpStatus::InternalServerError);
    }
}
