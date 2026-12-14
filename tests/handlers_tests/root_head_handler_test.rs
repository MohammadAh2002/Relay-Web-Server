use crate::helpers::capture_response;
use relay_web_server::handlers::root_head_handler::root_head_handler;

fn root_head_response() -> String {
    capture_response(root_head_handler)
}

#[cfg(test)]
mod tests_root_head_handler_function {
    use super::*;

    #[test]
    fn test_root_head_request_returns_ok_without_body() {
        let written = root_head_response();

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("source: relay_web_server\r\n"));
        assert!(written.contains("Creator: mohammad\r\n"));
        assert!(written.contains("Accept-Ranges: bytes\r\n"));
        assert!(!written.contains("Content-Length"));
        assert!(!written.contains("Content-Type"));
        assert!(written.ends_with("\r\n\r\n"));
    }
}
