use crate::helpers::mock_tcp_stream;
use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::request_parser;
use relay_web_server::http::models::http_header::HttpHeader;
use std::io::BufReader;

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

        let result = request_parser::parse_request_body(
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
            request_parser::parse_request_body(&mut buf_reader, &content_length(&"abs".to_string()));

        assert!(result.is_err());

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result =
            request_parser::parse_request_body(&mut buf_reader, &content_length(&"-1".to_string()));

        assert!(result.is_err());

        let stream = mock_tcp_stream(request_body);

        let mut buf_reader = BufReader::new(&stream);

        let result =
            request_parser::parse_request_body(&mut buf_reader, &content_length(&"".to_string()));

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

        let result = request_parser::parse_request_body(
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
            request_parser::parse_request_body(&mut buf_reader, &content_length(&9.to_string()));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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

        let result1 = request_parser::parse_request_body(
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

        let result2 = request_parser::parse_request_body(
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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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

        let result = request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("wrong"));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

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
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_body_parses_lowercase_header_names() {
        let request_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result = request_parser::parse_request_body(
            &mut buf_reader,
            &HttpHeader {
                key: "content-length".to_string(),
                value: request_body.len().to_string(),
            },
        );

        assert!(result.is_ok());

        let parsed = result.unwrap().unwrap();
        assert_eq!(parsed.body.as_ref().unwrap().len(), request_body.len());

        let request_body = "13\r\n{\"name\":\"mohammad\",\r\n\
            1C\r\n\"age\":24,\"city\":\"Jerusalem\"}\r\n\
            0\r\n\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result = request_parser::parse_request_body(
            &mut buf_reader,
            &HttpHeader {
                key: "transfer-encoding".to_string(),
                value: "chunked".to_string(),
            },
        );

        assert!(result.is_ok());

        let parsed = result.unwrap().unwrap();
        assert_eq!(
            parsed.body.as_ref().unwrap(),
            b"{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}"
        );
    }

    #[test]
    fn test_fail_incomplete_chunk() {
        let request_body = "A\r\nWiki\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_size_larger_than_available_chunk_data() {
        let request_body = "A\r\nmohammad\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_size_smaller_than_available_chunk_data() {
        let request_body = "5\r\nmohammad\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_body_header_names_should_be_case_insensitive() {
        let request_body = "{\"name\":\"mohammad\",\"age\":24,\"city\":\"Jerusalem\"}";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result = request_parser::parse_request_body(
            &mut buf_reader,
            &HttpHeader {
                key: "content-length".to_string(),
                value: request_body.len().to_string(),
            },
        );

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap().unwrap().body.as_ref().unwrap().len(),
            request_body.len()
        );

        let request_body = "4\r\nWiki\r\n0\r\n\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result = request_parser::parse_request_body(
            &mut buf_reader,
            &HttpHeader {
                key: "transfer-encoding".to_string(),
                value: "chunked".to_string(),
            },
        );

        assert!(result.is_ok());
        assert_eq!(result.unwrap().unwrap().body.as_ref().unwrap(), b"Wiki");
    }

    #[test]
    fn test_transfer_encoding_chunked_should_be_case_insensitive() {
        let request_body = "4\r\nWiki\r\n0\r\n\r\n";

        let stream = mock_tcp_stream(request_body);
        let mut buf_reader = BufReader::new(&stream);

        let result =
            request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("Chunked"));

        assert!(result.is_ok());
        assert_eq!(result.unwrap().unwrap().body.as_ref().unwrap(), b"Wiki");
    }

    #[test]
    fn test_forbidden_trailer_fields_should_be_rejected() {
        for trailer in ["Content-Length: 5", "Host: evil.example"] {
            let request_body = format!("4\r\nWiki\r\n0\r\n{trailer}\r\n\r\n");
            let stream = mock_tcp_stream(&request_body);
            let mut buf_reader = BufReader::new(&stream);

            let result =
                request_parser::parse_request_body(&mut buf_reader, &transfer_encoding("chunked"));

            assert!(result.is_err(), "expected error for trailer {trailer}");
        }
    }
}
