use crate::helpers::mock_tcp_stream_pair;
use relay_web_server::handlers::connection_handler::handle_connection;
use std::io::{Read, Write};

fn connection_response(raw_request: &str) -> String {
    let (mut client, server) = mock_tcp_stream_pair();

    client.write_all(raw_request.as_bytes()).unwrap();

    handle_connection(server);

    let mut buf = Vec::new();
    client.read_to_end(&mut buf).unwrap();

    String::from_utf8(buf).unwrap()
}

#[cfg(test)]
mod tests_connection_handler_function {
    use super::*;

    #[test]
    fn test_echo_path_routes_to_echo_handler() {
        let request = "GET /echo HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nhello";

        let written = connection_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("source: relay_web_server\r\n"));
        assert!(written.ends_with("\r\n\r\nhello"));
    }

    #[test]
    fn test_head_root_path_routes_to_root_head_handler() {
        let request = "HEAD / HTTP/1.1\r\nHost: localhost\r\n\r\n";

        let written = connection_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("source: relay_web_server\r\n"));
        assert!(written.contains("Creator: mohammad\r\n"));
        assert!(written.contains("Accept-Ranges: bytes\r\n"));
        assert!(!written.contains("Content-Length"));
        assert!(!written.contains("Content-Type"));
        assert!(written.ends_with("\r\n\r\n"));
    }

    #[test]
    fn test_staticfile_path_routes_to_static_files_handler() {
        let request = "GET /staticfile/main.html HTTP/1.1\r\nHost: localhost\r\n\r\n";

        let written = connection_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>Relay | Rust Web Server</title>"));
    }

    #[test]
    fn test_head_staticfile_path_returns_headers_without_body() {
        let request = "HEAD /staticfile/main.html HTTP/1.1\r\nHost: localhost\r\n\r\n";

        let written = connection_response(request);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("Content-Length: "));
        assert!(written.contains("Accept-Ranges: bytes\r\n"));
        assert!(!written.contains("<title>Relay | Rust Web Server</title>"));
        assert!(written.ends_with("\r\n\r\n"));
    }

    #[test]
    fn test_unknown_path_returns_404() {
        let request = "GET /unknown HTTP/1.1\r\nHost: localhost\r\n\r\n";

        let written = connection_response(request);

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(written.contains("<title>404 | Relay</title>"));
    }
}
