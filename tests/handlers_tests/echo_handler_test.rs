use crate::helpers::{capture_response, headers};
use relay_web_server::handlers::echo_handler::handel_echo_request;
use relay_web_server::http::enums::methods::HttpMethod;
use relay_web_server::http::models::http_header::HttpHeader;
use relay_web_server::http::models::http_request::HttpRequest;
use relay_web_server::http::models::parsed_path::ParsedPath;
use relay_web_server::http::models::parsed_request_body::ParsedRequestBody;
use std::collections::HashSet;

fn request(headers: HashSet<HttpHeader>, body: Option<ParsedRequestBody>) -> HttpRequest {
    HttpRequest::new(
        HttpMethod::POST,
        ParsedPath::new("/".to_string(), vec!["".to_string()], false),
        Vec::new(),
        "1.1".to_string(),
        headers,
        body,
    )
}

fn request_body(bytes: &[u8]) -> ParsedRequestBody {
    ParsedRequestBody {
        body: Some(bytes.to_vec()),
        trailers: None,
    }
}

fn echo_response(request: HttpRequest) -> String {
    capture_response(|stream| handel_echo_request(request, stream))
}

#[cfg(test)]
mod tests_echo_handler_function {
    use super::*;

    #[test]
    fn test_echo_request_with_body() {
        
        let headers = headers(&[
            ("Content-Type", "application/json"),
            ("X-Custom", "yes"),
        ]);

        let request = request(headers, Some(request_body(b"{\"ok\":true}")));

        let written = echo_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("source: relay_web_server\r\n"));
        assert!(written.contains("Content-Type: application/json\r\n"));
        assert!(written.contains("X-Custom: yes\r\n"));
        assert!(written.contains("Content-Length: 11\r\n"));
        assert!(written.ends_with("\r\n\r\n{\"ok\":true}"));
    }

    #[test]
    fn test_echo_request_strips_body_size_headers() {
        let headers = headers(&[
            ("content-length", "999"),
            ("TRANSFER-ENCODING", "chunked"),
        ]);

        let request = request(headers, Some(request_body(b"hello")));

        let written = echo_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(!written.contains("999"));
        assert!(!written.to_lowercase().contains("transfer-encoding"));
        assert!(written.contains("Content-Length: 5\r\n"));
        assert!(written.ends_with("\r\n\r\nhello"));
    }

    #[test]
    fn test_echo_request_without_body() {
        let request = request(HashSet::new(), None);

        let written = echo_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("source: relay_web_server\r\n"));
        assert!(!written.contains("Content-Length"));
        assert!(written.ends_with("\r\n\r\n"));
    }

    #[test]
    fn test_echo_request_with_empty_parsed_body() {
        let body = ParsedRequestBody {
            body: None,
            trailers: None,
        };

        let request = request(HashSet::new(), Some(body));

        let written = echo_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("source: relay_web_server\r\n"));
        assert!(!written.contains("Content-Length"));
        assert!(written.ends_with("\r\n\r\n"));
    }
}
