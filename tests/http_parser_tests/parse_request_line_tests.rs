use crate::helpers::mock_tcp_stream;
use relay_web_server::http::enums::methods::HttpMethod;
use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::request_parser;
use std::io::BufReader;

#[cfg(test)]
mod tests_parse_request_line_function {
    use super::*;

    #[test]
    fn test_parse_no_request_line() {
        let request = "   Host: localhost\r\n\
            Accept: application/json\r\n\
            Content-Length: 0\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_success_get_request_line() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            Content-Length: 0\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_ok());

        let result = result.unwrap();

        assert_eq!(result.method, HttpMethod::GET);
    }
    #[test]
    fn test_parse_success_post_request_line() {
        let request = "POST /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            Content-Length: 0\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_ok());

        let result = result.unwrap();

        assert_eq!(result.method, HttpMethod::POST);
    }

    #[test]
    fn test_parse_wrong_exting_method_request() {
        let request = "test /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidRequestMethod
        ));
    }

    #[test]
    fn test_parse_none_exting_method_request() {
        let request = "/users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_no_uri_method_request() {
        let request = "GET HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_no_http_version_method_request() {
        let request = "GET /users\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_request_line_should_reject_extra_tokens() {
        let stream = mock_tcp_stream("GET /users HTTP/1.1 extra\r\n");
        let mut reader = BufReader::new(&stream);

        let result = request_parser::parse_request_line(&mut reader);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidRequestLine
        ));
    }

    #[test]
    fn test_parse_request_line_should_reject_malformed_versions() {
        for request_line in [
            "GET /users HTTP/\r\n",
            "GET /users HTTP/1\r\n",
            "GET /users HTTP/1.x\r\n",
            "GET /users HTTP/1.1.1\r\n",
            "GET /users XYZ/1.1\r\n",
        ] {
            let stream = mock_tcp_stream(request_line);
            let mut reader = BufReader::new(&stream);

            let result = request_parser::parse_request_line(&mut reader);

            assert!(matches!(
                result.unwrap_err(),
                HttpParsingErrors::InvalidRequestLine
            ));
        }
    }
}
