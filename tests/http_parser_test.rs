use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::http_parser;
use relay_web_server::{http::enums::methods::HttpMethod, http::models::http_header::HttpHeader};
use std::io::Write;
use std::thread;
use std::{
    io::BufReader,
    net::{TcpListener, TcpStream},
};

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

        let result = http_parser::parse_request(stream);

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

        let result = http_parser::parse_request(stream);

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

        let result = http_parser::parse_request(stream);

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

        let result = http_parser::parse_request(stream);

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

        let result = http_parser::parse_request(stream);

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

        let result = http_parser::parse_request(stream);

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

        let result = http_parser::parse_request(stream);

        assert!(result.is_err());
    }
}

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

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_one_wrong_header() {
        let request = "GET /users\r\n\
         Host:\r\n\
        Accept: application/json\r\n\
        Content-Length: 10\r\n\
        \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_eof_header() {
        let request = "GET /users\r\n\
        Host:\r\n\
        \r\n
        Accept: application/json\r\n\
        Content-Length: 10\r\n\
        \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_no_new_lines_between_headers() {
        let request = "GET /users\r\n\
        Host:\r\n\
        Accept: application/json\
        Content-Length: 10\r\n\
        \r\n";

        // 2. Create a TCP stream containing the request
        let stream = mock_tcp_stream(request);

        let result = http_parser::parse_request(stream);

        assert!(result.is_err());
    }



}

#[cfg(test)]
mod tests_process_single_header_field {
    use super::*;

    #[test]
    fn test_valid_header() {
        let header = "Host: localhost";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_ok());

        let parsed = result.unwrap();
        assert_eq!(parsed.key, "Host");
        assert_eq!(parsed.value, "localhost");
    }

    #[test]
    fn test_valid_header_with_empty_value() {
        let header = "X-Custom-Header:";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_ok());

        let parsed = result.unwrap();
        assert_eq!(parsed.key, "X-Custom-Header");
        assert_eq!(parsed.value, "");
    }

    #[test]
    fn test_valid_header_with_allowed_token_characters() {
        let header = "X!#$%&'*+-.^_`|~: value";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_ok());
    }

    #[test]
    fn test_valid_header_with_leading_and_trailing_spaces() {
        let header = "Content-Type:   application/json   ";

        let result = http_parser::process_single_header_field(header).unwrap();

        assert_eq!(result.value, "application/json");
    }

    #[test]
    fn test_valid_header_with_horizontal_tabs() {
        let header = "Content-Type:\tapplication/json\t";

        let result = http_parser::process_single_header_field(header).unwrap();

        assert_eq!(result.value, "application/json");
    }

    #[test]
    fn test_valid_header_preserves_internal_whitespace() {
        let header = "X-Custom: hello world";

        let result = http_parser::process_single_header_field(header).unwrap();

        assert_eq!(result.value, "hello world");
    }

    #[test]
    fn test_invalid_header_missing_colon() {
        let header = "Host localhost";

        let result = http_parser::process_single_header_field(header);

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidHeader
        ));
    }

    #[test]
    fn test_invalid_header_empty_key() {
        let header = ": localhost";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_key_with_spaces() {
        let header = "Content Type: application/json";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_key_with_special_characters() {
        let header = "Host@: localhost";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_carriage_return() {
        let header = "Host: local\rhost";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_line_feed() {
        let header = "Host: local\nhost";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_null_byte() {
        let header = "Host: local\0host";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_control_character() {
        let header = "Host: local\x01host";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_header_value_with_delete_character() {
        let header = "Host: local\x7Fhost";

        let result = http_parser::process_single_header_field(header);

        assert!(result.is_err());
    }

    #[test]
    fn test_process_header_with_crlf() {
        let result = http_parser::process_single_header_field("Host: localhost\r\n");

        assert!(result.is_ok());
    }

    #[test]
    fn test_process_header_with_embedded_crlf() {
        let result = http_parser::process_single_header_field("Host: local\r\nhost");

        assert!(matches!(result, Err(HttpParsingErrors::InvalidHeader)));
    }
}

#[cfg(test)]
mod tests_parse_body_function {

    use super::*;

    fn content_length(length: &str) -> HttpHeader {
        HttpHeader {
            key: "Content-Length".to_string(),
            value: length.to_string(),
        }
    }
    fn transfer_encoding(value: &str) -> HttpHeader {
        HttpHeader {
            key: "Transfer-Encoding".to_string(),
            value: value.to_string(),
        }
    }

    #[test]
    fn test_success_request_with_body_content_length_header() {
        let request_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result = http_parser::parse_request_body(
            &mut buf_reader,
            &content_length(&request_body.len().to_string()),
        );

        assert!(result.is_ok());

        let result = result.unwrap().unwrap();

        assert!(result.body.is_some());
        assert!(result.trailers.is_none());
        assert_eq!(result.body.as_ref().unwrap().len(), request_body.len());
    }

    #[test]
    fn test_invalid_content_length() {
        let request_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &content_length(&"abs".to_string()));

        assert!(result.is_err());

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &content_length(&"-1".to_string()));

        assert!(result.is_err());

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &content_length(&"".to_string()));

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidRequestBody
        ));
    }

    #[test]
    fn test_success_request_with_content_length_bigger_than_available_data() {
        let request_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result = http_parser::parse_request_body(
            &mut buf_reader,
            &content_length(&(request_body.len() + 1).to_string()),
        );

        assert!(result.is_err());
    }
    #[test]
    fn test_success_request_with_content_length_smaller_than_available_data() {
        let request_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &content_length(&9.to_string()));

        assert!(result.is_ok());

        let result = result.unwrap().unwrap();

        assert!(result.body.is_some());
        assert_eq!(result.body.as_ref().unwrap().len(), 9);
    }

    #[test]
    fn test_success_request_with_body_transfer_encoding_header() {
        let request_body = "13\r\n{\"name\":\"mohammad\",\r\n\
            1C\r\n\"age\":24,\"city\":\"Jerusalem\"}\r\n\
            0\r\n\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_ok());

        let result = result.unwrap().unwrap();

        let expected_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        // Check the decoded body
        assert_eq!(result.body.as_ref().unwrap(), expected_body.as_bytes());

        assert!(result.trailers.is_none());
    }

    #[test]
    fn test_fail_request_with_incorrect_chunk_terminator() {
        let request_body = "13\r\n{\"name\":\"mohammad\",\r\n\
            1C\r\n\"age\":24,\"city\":\"Jerusalem\"}\r\n\
            0\r\n\r";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_request_with_invalid_chunk_size_transfer_encoding_header() {
        let request_body = "xfh\r\n{\"name\":\"mohammad\",\r\n\
            1C\r\n\"age\":24,\"city\":\"Jerusalem\"}\r\n\
            0\r\n\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(matches!(
            result.unwrap_err(),
            HttpParsingErrors::InvalidRequestBody
        ));
    }

    #[test]
    fn test_request_worng_body_size_header() {
        let request_body1 = "13\r\n{\"name\":\"mohammad\",\r\n\
            1C\r\n\"age\":24,\"city\":\"Jerusalem\"}\r\n\
            0\r\n\r\n";

        let stream1 = mock_tcp_stream(request_body1);

        let mut buf_reader1 = BufReader::new(&stream1);

        let result1 = http_parser::parse_request_body(
            &mut buf_reader1,
            &HttpHeader {
                key: "wrong_header".to_string(),
                value: "chunked".to_string(),
            },
        );

        assert!(result1.unwrap().is_none());

        let request_body2 = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream2 = mock_tcp_stream(request_body2);

        let mut buf_reader2 = BufReader::new(&stream2);

        let result2 = http_parser::parse_request_body(
            &mut buf_reader2,
            &HttpHeader {
                key: "wrong_header".to_string(),
                value: "500".to_string(),
            },
        );

        assert!(result2.unwrap().is_none());
    }

    #[test]
    fn test_success_request_with_trailers() {
        let request_body = "4\r\nWiki\r\n\
            0\r\n\
            Checksum: 12345\r\n\
            \r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_ok());

        let result = result.unwrap().unwrap();

        assert_eq!(result.body.as_ref().unwrap(), b"Wiki");

        assert!(result.trailers.is_some());

        assert_eq!(result.trailers.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_success_request_with_multiple_trailers() {
        let request_body = "4\r\nWiki\r\n\
            0\r\n\
            Checksum: 12345\r\n\
            size: 55mb\r\n\
            sender: mohammad\r\n\
            \r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_ok());

        let result = result.unwrap().unwrap();

        assert_eq!(result.body.as_ref().unwrap(), b"Wiki");

        assert!(result.trailers.is_some());

        assert_eq!(result.trailers.as_ref().unwrap().len(), 3);
    }

    #[test]
    fn test_wrong_transfer_encoding_header_value() {
        let request_body = "13\r\n{\"name\":\"mohammad\",\r\n\
            1C\r\n\"age\":24,\"city\":\"Jerusalem\"}\r\n\
            0\r\n\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result = http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("wrong"));

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_request_with_bad_trailers() {
        let request_body = "4\r\nWiki\r\n\
            0\r\n\
            Checksum 12345\r\n\
            \r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_success_with_empty_trailers() {
        let request_body = "4\r\nWiki\r\n\
            0\r\n\
            \r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_ok());

        let parsed = result.unwrap().unwrap();
        assert!(parsed.trailers.is_none());
    }

    #[test]
    fn test_fail_request_with_missing_trailer_ending() {
        let request_body = "4\r\nWiki\r\n\
                            0\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_request_with_no_end_trailers() {
        let request_body = "4\r\nWiki\r\n\
            0\r\n\
            Checksum: 12345\r\n\
            ";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_request_with_case_sensetive_content_length_and_transfer_encoding_headers() {
        let request_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result = http_parser::parse_request_body(
            &mut buf_reader,
            &HttpHeader {
                key: "content-length".to_string(),
                value: request_body.len().to_string(),
            },
        );

        assert!(result.is_ok());

        let parsed = result.unwrap();
        assert!(parsed.is_none());

        let request_body = "13\r\n{\"name\":\"mohammad\",\r\n\
            1C\r\n\"age\":24,\"city\":\"Jerusalem\"}\r\n\
            0\r\n\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result = http_parser::parse_request_body(
            &mut buf_reader,
            &HttpHeader {
                key: "transfer-encoding".to_string(),
                value: "chunked".to_string(),
            },
        );

        assert!(result.is_ok());

        let parsed = result.unwrap();
        assert!(parsed.is_none());
    }

    #[test]
    fn test_fail_incomplete_chunk() {
        let request_body = "A\r\nWiki\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_size_larger_than_available_chunk_data() {
        let request_body = "A\r\nmohammad\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_size_smaller_than_available_chunk_data() {
        let request_body = "5\r\nmohammad\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            http_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }
}

#[cfg(test)]
mod tests_error_status_code {
    use super::*;
    use relay_web_server::http::enums::status_code::HttpStatus;
    use std::io;

    #[test]
    fn test_client_errors_map_to_bad_request() {
        let client_errors = [
            HttpParsingErrors::InvalidRequest,
            HttpParsingErrors::InvalidRequestMethod,
            HttpParsingErrors::InvalidHeader,
            HttpParsingErrors::InvalidRequestLine,
            HttpParsingErrors::InvalidRequestBody,
            HttpParsingErrors::ConflictingBodyHeaders,
            HttpParsingErrors::FailToParse,
        ];

        for error in client_errors {
            assert_eq!(error.status_code(), HttpStatus::BadRequest);
        }
    }

    #[test]
    fn test_io_error_maps_to_internal_server_error() {
        let error = HttpParsingErrors::Io(io::Error::new(io::ErrorKind::UnexpectedEof, "eof"));

        assert_eq!(error.status_code(), HttpStatus::InternalServerError);
    }
}

fn mock_tcp_stream(request: &str) -> TcpStream {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let request = request.to_string();

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();

        stream.write_all(request.as_bytes()).unwrap();
    });

    TcpStream::connect(address).unwrap()
}

#[cfg(test)]
mod tests_uri_path {
    use super::*;

    #[test]
    fn test_valid_root_path() {
        assert!(http_parser::is_valid_uri_path("/").is_ok());
    }

    #[test]
    fn test_valid_simple_path() {
        assert!(http_parser::is_valid_uri_path("/users").is_ok());
    }

    #[test]
    fn test_valid_nested_path() {
        assert!(http_parser::is_valid_uri_path("/users/profile/settings").is_ok());
    }

    #[test]
    fn test_valid_path_with_trailing_slash() {
        assert!(http_parser::is_valid_uri_path("/users/profile/").is_ok());
    }

    #[test]
    fn test_valid_path_with_consecutive_slashes() {
        assert!(http_parser::is_valid_uri_path("/users//profile").is_ok());
    }

    #[test]
    fn test_valid_path_with_only_slashes() {
        assert!(http_parser::is_valid_uri_path("///").is_ok());
    }

    #[test]
    fn test_valid_path_with_unreserved_characters() {
        assert!(http_parser::is_valid_uri_path("/users-123/profile_name/~user").is_ok());
    }

    #[test]
    fn test_valid_path_with_sub_delimiters() {
        assert!(http_parser::is_valid_uri_path("/users!$&'()*+,;=").is_ok());
    }

    #[test]
    fn test_valid_path_with_colon_and_at() {
        assert!(http_parser::is_valid_uri_path("/user:admin@localhost").is_ok());
    }

    #[test]
    fn test_valid_path_with_percent_encoding() {
        assert!(http_parser::is_valid_uri_path("/hello%20world").is_ok());
    }

    #[test]
    fn test_valid_path_with_encoded_slash() {
        assert!(http_parser::is_valid_uri_path("/users%2Fprofile").is_ok());
    }

    #[test]
    fn test_valid_path_with_lowercase_hex_encoding() {
        assert!(http_parser::is_valid_uri_path("/users%2fprofile").is_ok());
    }

    #[test]
    fn test_valid_path_with_multiple_percent_encodings() {
        assert!(http_parser::is_valid_uri_path("/hello%20world%21").is_ok());
    }

    #[test]
    fn test_valid_path_with_encoded_null_byte() {
        assert!(http_parser::is_valid_uri_path("/file%00").is_ok());
    }

    #[test]
    fn test_invalid_empty_path() {
        assert!(matches!(
            http_parser::is_valid_uri_path(""),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_path_without_leading_slash() {
        assert!(matches!(
            http_parser::is_valid_uri_path("users"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_nested_path_without_leading_slash() {
        assert!(matches!(
            http_parser::is_valid_uri_path("users/profile"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_path_with_space() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/hello world"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_path_with_hash() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users#profile"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_path_with_square_brackets() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users[profile]"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_path_with_backslash() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users\\profile"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_path_with_raw_unicode() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users/שלום"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_percent_encoding_without_hex_digits() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users/%"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_percent_encoding_with_one_hex_digit() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users/%2"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_percent_encoding_with_non_hex_digits() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users/%GG"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_percent_encoding_with_one_non_hex_digit() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users/%2G"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_percent_encoding_with_trailing_percent() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users/profile%"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_invalid_percent_encoding_with_incomplete_sequence() {
        assert!(matches!(
            http_parser::is_valid_uri_path("/users/%A"),
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_parse_root_path() {
        let result = http_parser::parse_uri_path("/");

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), vec![""]);
    }

    #[test]
    fn test_parse_simple_path() {
        let result = http_parser::parse_uri_path("/users");

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), vec!["users"]);
    }

    #[test]
    fn test_parse_nested_path() {
        let result = http_parser::parse_uri_path("/users/profile/settings");

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            vec!["users", "profile", "settings"]
        );
    }

    #[test]
    fn test_parse_path_with_trailing_slash() {
        let result = http_parser::parse_uri_path("/users/profile/");

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            vec!["users", "profile", ""]
        );
    }

    #[test]
    fn test_parse_path_with_consecutive_slashes() {
        let result = http_parser::parse_uri_path("/users//profile");

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            vec!["users", "", "profile"]
        );
    }

    #[test]
    fn test_parse_path_with_encoded_slash() {
        let result = http_parser::parse_uri_path("/users%2Fprofile");

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            vec!["users%2Fprofile"]
        );
    }

    #[test]
    fn test_parse_path_preserves_segment_order() {
        let result = http_parser::parse_uri_path("/a/b/c/d");

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            vec!["a", "b", "c", "d"]
        );
    }


    #[test]
    fn test_parse_invalid_path() {
        let result = http_parser::parse_uri_path("users/profile");

        assert!(matches!(
            result,
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_parse_path_with_invalid_percent_encoding() {
        let result = http_parser::parse_uri_path("/users/%GG");

        assert!(matches!(
            result,
            Err(HttpParsingErrors::InvalidPath)
        ));
    }

    #[test]
    fn test_parse_path_with_invalid_character() {
        let result = http_parser::parse_uri_path("/users profile");

        assert!(matches!(
            result,
            Err(HttpParsingErrors::InvalidPath)
        ));
    }
}
