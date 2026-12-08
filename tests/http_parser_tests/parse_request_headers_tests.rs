use crate::helpers::mock_tcp_stream;
use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::request_parser;

#[cfg(test)]
mod tests_parse_request_headers_function {
    use super::*;

    #[test]
    fn test_parse_success_header() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept: application/json\r\n\
            Content-Length: 0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(result.is_ok());

        let request = result.unwrap();
        assert!(request.headers.iter().any(|header| header.key == "Host"));
        assert!(
            request
                .headers
                .iter()
                .any(|header| header.key.eq_ignore_ascii_case("content-length"))
        );
    }

    #[test]
    fn test_parse_one_wrong_header() {
        let request = "GET /users HTTP/1.1\r\n\
            Bad Header: value\r\n\
            Content-Length: 0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidHeader
        ));
    }

    #[test]
    fn test_parse_eof_header() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidHeader
        ));
    }

    #[test]
    fn test_parse_header_missing_colon() {
        let request = "GET /users HTTP/1.1\r\n\
            Host: localhost\r\n\
            Accept application/json\r\n\
            Content-Length: 0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request);

        let result = request_parser::parse_request(&stream);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidHeader
        ));
    }
}

#[cfg(test)]
mod tests_process_single_header_field {
    use super::*;

    #[test]
    fn test_valid_header() {
        let header = "Host: localhost";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_ok());

        let parsed = result.unwrap();
        assert_eq!(parsed.key, "Host");
        assert_eq!(parsed.value, "localhost");
    }

    #[test]
    fn test_valid_header_with_empty_value() {
        let header = "X-Custom-Header:";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_ok());

        let parsed = result.unwrap();
        assert_eq!(parsed.key, "X-Custom-Header");
        assert_eq!(parsed.value, "");
    }

    #[test]
    fn test_valid_header_with_allowed_token_characters() {
        let header = "X!#$%&'*+-.^_`|~: value";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_ok());
    }

    #[test]
    fn test_valid_header_with_leading_and_trailing_spaces() {
        let header = "Content-Type:   application/json   ";

        let result = request_parser::process_single_header_field(header).unwrap();

        assert_eq!(result.value, "application/json");
    }

    #[test]
    fn test_valid_header_with_horizontal_tabs() {
        let header = "Content-Type:\tapplication/json\t";

        let result = request_parser::process_single_header_field(header).unwrap();

        assert_eq!(result.value, "application/json");
    }

    #[test]
    fn test_valid_header_preserves_internal_whitespace() {
        let header = "X-Custom: hello world";

        let result = request_parser::process_single_header_field(header).unwrap();

        assert_eq!(result.value, "hello world");
    }

    #[test]
    fn test_invalid_header_missing_colon() {
        let header = "Host localhost";

        let result = request_parser::process_single_header_field(header);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidHeader
        ));
    }

    #[test]
    fn test_invalid_header_empty_key() {
        let header = ": localhost";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_key_with_spaces() {
        let header = "Content Type: application/json";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_key_with_special_characters() {
        let header = "Host@: localhost";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_carriage_return() {
        let header = "Host: local\rhost";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_line_feed() {
        let header = "Host: local\nhost";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_null_byte() {
        let header = "Host: local\0host";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_control_character() {
        let header = "Host: local\x01host";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_delete_character() {
        let header = "Host: local\x7Fhost";

        let result = request_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_process_header_with_crlf() {
        let result = request_parser::process_single_header_field("Host: localhost\r\n");

        assert!(result.is_ok());
    }

    #[test]
    fn test_process_header_with_embedded_crlf() {
        let result = request_parser::process_single_header_field("Host: local\r\nhost");

        assert!(matches!(result, Err(HttpParsingErrors::InvalidHeader)));
    }
}
