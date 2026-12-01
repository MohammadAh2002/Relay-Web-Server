use crate::helpers::mock_tcp_stream;
use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::http_parser;

#[cfg(test)]
mod tests_main_parse_function {
    use super::*;

    #[test]
    fn test_success_request() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            Content-Length: 0\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_ok());
    }

    #[test]
    fn test_fail_request() {
        let request = "";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidRequestLine
        ));
    }

    #[test]
    fn test_request_with_both_missing_content_length_and_transfer_encoding_headers() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_err());
    }

    #[test]
    fn test_request_with_both_content_length_and_transfer_encoding_headers() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            Content-Length: 10\r\n\
            Transfer-Encoding: chunked\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::ConflictingBodyHeaders
        ));
    }

    #[test]
    fn test_request_with_case_sensetive_content_length_and_transfer_encoding_headers() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            content-length: 10\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_err());

        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            transfer-encoding: chunked\r\n\
            \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_err());
    }
}

