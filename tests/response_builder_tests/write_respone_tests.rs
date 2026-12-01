use crate::helpers::{header, mock_tcp_stream_read, response};
use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::response_builder;
use std::collections::HashSet;

#[cfg(test)]
mod tests_write_respone_function {
    use super::*;

    #[test]
    fn test_success_write_respone() {

        let mut headers = HashSet::new();
        headers.insert(header("Content-Type", "application/json"));

        let response = response(
            HttpStatus::Ok,
            headers,
            Some(b"{\"ok\":true}".to_vec()),
        );

        let (stream, rx) = mock_tcp_stream_read();

        let result = response_builder::write_respone(&stream, response);

        drop(stream);

        assert!(result.is_ok());

        let written = String::from_utf8(rx.recv().unwrap()).unwrap();
        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: application/json\r\n"));
        assert!(written.ends_with("\r\n\r\n{\"ok\":true}"));
    }

    #[test]
    fn test_fail_write_respone_with_default_status() {
        let response = response(HttpStatus::Default, HashSet::new(), None);

        let (stream, _rx) = mock_tcp_stream_read();

        let result = response_builder::write_respone(&stream, response);

        assert!(result.is_err());
    }
}
