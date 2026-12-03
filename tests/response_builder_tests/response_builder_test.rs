use crate::helpers::{header, response};
use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::response_builder;
use std::collections::HashSet;

#[cfg(test)]
mod tests_build_respone_function {
    use super::*;

    #[test]
    fn test_success_build_respone() {
        let mut headers = HashSet::new();
        headers.insert(header("Content-Type", "text/plain"));

        let response = response(HttpStatus::Ok, headers, Some(b"hello".to_vec()));

        let result = response_builder::build_respone(response);

        assert!(result.is_ok());

        let bytes = result.ok().unwrap();
        let raw = String::from_utf8_lossy(&bytes).to_string();

        assert_eq!(
            raw,
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\nhello"
        );
    }

    #[test]
    fn test_success_build_respone_without_headers_or_body() {
        let response = response(HttpStatus::Ok, HashSet::new(), None);

        let result = response_builder::build_respone(response);

        assert!(result.is_ok());

        let bytes = result.ok().unwrap();
        assert_eq!(bytes, b"HTTP/1.1 200 OK\r\n\r\n".to_vec());
    }

    #[test]
    fn test_fail_build_respone_with_invalid_header() {
        let mut headers = HashSet::new();
        // header value with CR/LF fails validation inside build_headers
        headers.insert(header("X-Bad", "line1\r\nline2"));

        let response = response(HttpStatus::Ok, headers, None);

        let result = response_builder::build_respone(response);

        assert!(result.is_err());
    }

    #[test]
    fn test_build_respone_without_headers_should_not_emit_extra_crlf() {
        let response = response(HttpStatus::Ok, HashSet::new(), None);

        let result = response_builder::build_respone(response).ok().unwrap();

        assert_eq!(result, b"HTTP/1.1 200 OK\r\n\r\n".to_vec());
    }

    #[test]
    fn test_build_respone_should_preserve_binary_body() {
        let binary_body = vec![0x89, 0x50, 0x4E, 0x47, 0x00, 0xFF, 0xFE];
        let response = response(HttpStatus::Ok, HashSet::new(), Some(binary_body.clone()));

        let result = response_builder::build_respone(response).ok().unwrap();

        assert!(result.ends_with(&binary_body));
    }
}
