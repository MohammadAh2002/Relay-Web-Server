use crate::helpers::capture_response;
use relay_web_server::handlers::static_files_handler::handel_static_file_request;

fn static_file_response(path: &str) -> String {
    capture_response(|stream| handel_static_file_request(path, stream))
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
        assert!(written.contains("<title>Relay | Built from the Wire Up</title>"));
    }

    #[test]
    fn test_static_file_request_index_with_trailing_slash() {
        let written = static_file_response("/staticfile/");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>Relay | Built from the Wire Up</title>"));
    }

    #[test]
    fn test_static_file_request_existing_file() {
        let written = static_file_response("/staticfile/main.html");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>Relay | Built from the Wire Up</title>"));
    }

    #[test]
    fn test_static_file_request_missing_file_returns_404_page() {
        let written = static_file_response("/staticfile/wrong.html");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>404 | Relay Web Server</title>"));
    }

    #[test]
    fn test_static_file_request_non_staticfile_path_returns_404() {
        let written = static_file_response("/other/path");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>404 | Relay Web Server</title>"));

        let written = static_file_response("");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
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
                written.contains("<title>404 | Relay Web Server</title>"),
                "expected 404 page for {path}"
            );
        }
    }
}
