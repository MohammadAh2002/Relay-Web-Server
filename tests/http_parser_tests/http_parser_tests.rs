use crate::helpers::mock_tcp_stream;
use relay_web_server::http::enums::methods::HttpMethod;
use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::request_parser;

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

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_ok());

        let request = result.unwrap();
        assert_eq!(request.method, HttpMethod::GET);
        assert_eq!(request.path.raw, "/users");
        assert_eq!(request.path.segments, vec!["users"]);
        assert_eq!(request.version, "1.1");
        assert!(request.headers.iter().any(|header| header.key == "Host"));
        assert!(request.body.is_some());
        assert!(request.body.as_ref().unwrap().body.is_none());
    }

    #[test]
    fn test_fail_request() {
        let request = "";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidRequestLine
        ));
    }

    #[test]
    fn test_request_with_both_content_length_and_transfer_encoding_headers() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            Content-Length: 10\r\n\
            Transfer-Encoding: chunked\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::ConflictingBodyHeaders
        ));
    }

    #[test]
    fn test_parse_request_with_query_parameters() {
        let request = "GET /users?active=true&page=2 HTTP/1.1\r\n\
            Host: localhost\r\n\
            Content-Length: 0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream).unwrap();

        assert_eq!(result.path.segments, vec!["users"]);
        assert!(!result.path.trailing_slash);
        assert_eq!(result.queryparameter.len(), 2);
        assert_eq!(result.queryparameter[0].key, "active");
        assert_eq!(result.queryparameter[0].value, "true");
        assert_eq!(result.queryparameter[1].key, "page");
        assert_eq!(result.queryparameter[1].value, "2");
    }

    #[test]
    fn test_request_without_body_headers_should_have_empty_body() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_ok());
        assert!(result.unwrap().body.is_none());
    }

    #[test]
    fn test_request_with_case_insensitive_body_headers_should_parse() {
        let request = "POST /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            content-length: 0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_ok());
        assert!(result.unwrap().body.is_some());

        let request = "POST /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            transfer-encoding: chunked\r\n\
            \r\n\
            0\r\n\r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_ok());
        assert!(result.unwrap().body.is_some());
    }

    #[test]
    fn test_request_with_duplicate_content_length_should_be_rejected() {
        let request = "POST /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Content-Length: 0\r\n\
            Content-Length: 0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_err());
    }
    #[test]
    fn test_parsed_path_raw_should_not_include_query() {
        let request = "GET /users?active=true HTTP/1.1\r\n\
            Host: localhost\r\n\
            Content-Length: 0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream).unwrap();

        assert_eq!(result.path.raw, "/users");
    }
}
