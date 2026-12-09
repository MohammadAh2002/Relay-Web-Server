use crate::helpers::{headers, response, with_mock_stream};
use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::respone_writer;

#[cfg(test)]
mod tests_write_respone_function {
    use super::*;

    #[test]
    fn test_success_write_respone() {
        let headers = headers(&[("Content-Type", "application/json")]);

        let response = response(HttpStatus::Ok, headers, Some(b"{\"ok\":true}".to_vec()));

        let (result, written) =
            with_mock_stream(|stream| respone_writer::write_respone(stream, response));

        assert!(result.is_ok());
        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: application/json\r\n"));
        assert!(written.ends_with("\r\n\r\n{\"ok\":true}"));
    }

    #[test]
    fn test_fail_write_respone_with_default_status() {
        let response = response(HttpStatus::Default, headers(&[]), None);

        let (result, _written) =
            with_mock_stream(|stream| respone_writer::write_respone(stream, response));

        assert!(result.is_err());
    }
}
