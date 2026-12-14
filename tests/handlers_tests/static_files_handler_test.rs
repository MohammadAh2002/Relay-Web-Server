use crate::helpers::{capture_response, request};
use relay_web_server::handlers::static_files_handler::handel_static_file_request;
use relay_web_server::http::enums::methods::HttpMethod;
use std::collections::HashSet;

fn static_file_response(path: &str) -> String {
    capture_response(|stream| {
        handel_static_file_request(
            path,
            stream,
            &request(
                HttpMethod::GET,
                "/staticfile/main.html",
                HashSet::new(),
                None,
            ),
        )
    })
}

fn static_file_response_with_method(path: &str, method: HttpMethod) -> String {
    capture_response(|stream| {
        handel_static_file_request(
            path,
            stream,
            &request(method, "/staticfile/main.html", HashSet::new(), None),
        )
    })
}

#[cfg(test)]
mod tests_static_files_handler_function {
    use super::*;

    #[test]
    fn test_static_file_request_index_without_trailing_slash() {
        let written = static_file_response("/staticfile");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("Content-Length: "));
        assert!(written.contains("<title>Relay | Rust Web Server</title>"));
    }

    #[test]
    fn test_static_file_request_index_with_trailing_slash() {
        let written = static_file_response("/staticfile/");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>Relay | Rust Web Server</title>"));
    }

    #[test]
    fn test_static_file_request_existing_file() {
        let written = static_file_response("/staticfile/main.html");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>Relay | Rust Web Server</title>"));
    }

    #[test]
    fn test_static_file_request_missing_file_returns_404_page() {
        let written = static_file_response("/staticfile/wrong.html");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>404 | Relay</title>"));
    }

    #[test]
    fn test_static_file_request_non_staticfile_path_returns_404() {
        let written = static_file_response("/other/path");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>404 | Relay</title>"));

        let written = static_file_response("");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
    }

    #[test]
    fn test_static_file_head_request_returns_headers_without_body() {
        let written = static_file_response_with_method("/staticfile/main.html", HttpMethod::HEAD);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("Content-Length: "));
        assert!(!written.contains("<title>Relay | Rust Web Server</title>"));
        assert!(written.ends_with("\r\n\r\n"));
    }

    #[test]
    fn test_static_file_request_rejects_directory_traversal() {
        for path in [
            "/staticfile/../main.html",
            "/staticfile/../../Cargo.toml",
            "/staticfile/%2e%2e/main.html",
        ] {
            let written = static_file_response(path);

            assert!(
                written.starts_with("HTTP/1.1 404 Not Found\r\n"),
                "expected 404 for {path}"
            );
            assert!(
                written.contains("<title>404 | Relay</title>"),
                "expected 404 page for {path}"
            );
        }
    }
}
