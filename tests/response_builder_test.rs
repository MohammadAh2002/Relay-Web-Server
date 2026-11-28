use relay_web_server::http::response_builder;
use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::models::http_header::HttpHeader;
use relay_web_server::http::models::http_response::HttpResponse;

use std::collections::HashSet;
use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;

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

        assert!(raw.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(raw.contains("Content-Type: text/plain\r\n"));
        assert!(raw.contains("\r\n\r\nhello"));
    }

    #[test]
    fn test_success_build_respone_without_body() {
        let response = response(HttpStatus::Ok, HashSet::new(), None);

        let result = response_builder::build_respone(response);

        assert!(result.is_ok());

        let raw = String::from_utf8_lossy(&result.ok().unwrap()).to_string();
        assert!(raw.ends_with("\r\n\r\n"));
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
}

#[cfg(test)]
mod tests_build_status_line_function {
    use super::*;

    #[test]
    fn test_success_build_status_line_ok() {
        let result = response_builder::build_status_line(&HttpStatus::Ok);
        assert!(result.is_ok());
        assert_eq!(result.ok().unwrap(), "HTTP/1.1 200 OK");
    }

    #[test]
    fn test_success_build_status_line_not_found() {
        let result = response_builder::build_status_line(&HttpStatus::NotFound);
        assert!(result.is_ok());
        assert_eq!(result.ok().unwrap(), "HTTP/1.1 404 Not Found");
    }

    #[test]
    fn test_fail_build_status_line_default_status() {  
        let result = response_builder::build_status_line(&HttpStatus::Default);
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_build_status_line_zero_code_status() {
        let result = response_builder::build_status_line(&HttpStatus::Default);
        assert!(result.is_err());
        assert!(result.err().unwrap().status == HttpStatus::InternalServerError);
    }
}

#[cfg(test)]
mod tests_build_headers_function {
    use super::*;

    #[test]
    fn test_success_build_headers() {
        let mut headers = HashSet::new();
        headers.insert(header("Host", "localhost"));
        headers.insert(header("Content-Type", "application/json"));

        let result = response_builder::build_headers(&headers);

        assert!(result.is_ok());

        let list = result.ok().unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.contains(&"Host: localhost".to_string()));
        assert!(list.contains(&"Content-Type: application/json".to_string()));
    }

    #[test]
    fn test_success_build_headers_empty_set() {
        let headers = HashSet::new();

        let result = response_builder::build_headers(&headers);

        assert!(result.is_ok());
        assert!(result.ok().unwrap().is_empty());
    }

    #[test]
    fn test_fail_build_headers_invalid_header_name() {
        let mut headers = HashSet::new();
        headers.insert(header("Bad Header", "value"));

        let result = response_builder::build_headers(&headers);

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_build_headers_crlf_injection() {
        let mut headers = HashSet::new();
        headers.insert(header("X-Inject", "value\r\nSet-Cookie: hacked"));

        let result = response_builder::build_headers(&headers);

        assert!(result.is_err());
    }
}

#[cfg(test)]
mod tests_validate_header_function {
    use super::*;

    #[test]
    fn test_success_validate_header() {
        let result = response_builder::validate_header("Content-Type: application/json");
        assert!(result.is_ok());
    }

    #[test]
    fn test_success_validate_header_with_special_token_chars() {
        // "!#$%&'*+-.^_`|~" are allowed in header names
        let result = response_builder::validate_header("X-Custom_Header!#$%&'*+-.^_`|~: value");
        assert!(result.is_ok());
    }

    #[test]
    fn test_fail_validate_header_missing_colon() {
        // Tests split_once(':') returning None
        let result = response_builder::validate_header("NoColonHere value");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_empty_key() {
        // Tests `key.is_empty()` guard
        let result = response_builder::validate_header(": value");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_invalid_key_characters() {
        // space and non-ASCII are not valid token chars
        let result = response_builder::validate_header("Bad Header: value");
        assert!(result.is_err());

        let result = response_builder::validate_header("Bäd: value");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_crlf_in_value() {
        // Tests value.contains('\r') || value.contains('\n')
        let result = response_builder::validate_header("X-Test: line1\r\nline2");
        assert!(result.is_err());

        let result = response_builder::validate_header("X-Test: line1\nline2");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_forbidden_control_characters() {
        // Tests bytes < 0x20 (except tab) and 0x7F check
        let result = response_builder::validate_header("X-Test: bad\x01value");
        assert!(result.is_err());

        let result = response_builder::validate_header("X-Test: bad\x7Fvalue");
        assert!(result.is_err());
    }

    #[test]
    fn test_success_validate_header_tab_in_value() {
        // tab (0x09) is explicitly allowed
        let result = response_builder::validate_header("X-Test: col1\tcol2");
        assert!(result.is_ok());
    }
}

#[cfg(test)]
mod tests_build_body_function {
    use super::*;

    #[test]
    fn test_success_build_body_allowed_status() {
        // Tests the `body_allowed_list.contains` true branch
        for status in [
            HttpStatus::Ok,
            HttpStatus::Created,
            HttpStatus::BadRequest,
            HttpStatus::NotFound,
            HttpStatus::InternalServerError,
        ] {
            let response = response(status, HashSet::new(), Some(b"body".to_vec()));
            let result = response_builder::build_body(&response);
            assert!(result.is_some());
        }
    }

    #[test]
    fn test_success_build_body_returns_none_for_disallowed_status() {
        // Tests the else branch: Default status isn't in the allow-list
        let response = response(HttpStatus::Default, HashSet::new(), Some(b"body".to_vec()));
        let result = response_builder::build_body(&response);
        assert!(result.is_none());
    }

    #[test]
    fn test_success_build_body_with_none_body() {
        // body: None -> as_deref()? returns None from the whole function
        let response = response(HttpStatus::Ok, HashSet::new(), None);
        let result = response_builder::build_body(&response);
        assert!(result.is_none());
    }
}

fn header(key: &str, value: &str) -> HttpHeader {
    HttpHeader {
        key: key.to_string(),
        value: value.to_string(),
    }
}

fn response(status: HttpStatus, headers: HashSet<HttpHeader>, body: Option<Vec<u8>>) -> HttpResponse {
    HttpResponse { status, headers, body }
}

fn mock_tcp_stream_read() -> (TcpStream, mpsc::Receiver<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();

        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).unwrap();
        
        tx.send(buf).unwrap();
    });

    (TcpStream::connect(address).unwrap(), rx)
}
