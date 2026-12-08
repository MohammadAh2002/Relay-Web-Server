use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::request_parser;

#[cfg(test)]
mod tests_query_parameters {
    use super::*;

    #[test]
    fn test_parse_single_parameter() {
        let result = request_parser::parse_query_parameters("name=john").unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].key, "name");
        assert_eq!(result[0].value, "john");
    }

    #[test]
    fn test_parse_multiple_parameters() {
        let result = request_parser::parse_query_parameters("name=john&page=2").unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].key, "name");
        assert_eq!(result[0].value, "john");
        assert_eq!(result[1].key, "page");
        assert_eq!(result[1].value, "2");
    }

    #[test]
    fn test_parse_duplicate_parameters() {
        let result = request_parser::parse_query_parameters("tag=rust&tag=networking").unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].key, "tag");
        assert_eq!(result[0].value, "rust");
        assert_eq!(result[1].key, "tag");
        assert_eq!(result[1].value, "networking");
    }

    #[test]
    fn test_parse_parameter_with_multiple_equal_signs() {
        let result = request_parser::parse_query_parameters("q=hello=world").unwrap();

        assert_eq!(result[0].key, "q");
        assert_eq!(result[0].value, "hello=world");
    }

    #[test]
    fn test_parse_percent_encoded_value() {
        let result = request_parser::parse_query_parameters("q=hello%20world").unwrap();

        assert_eq!(result[0].value, "hello%20world");
    }

    #[test]
    fn test_parse_empty_query_errors() {
        assert!(matches!(
            request_parser::parse_query_parameters(""),
            Err(HttpParsingErrors::Invalidqueryparameter)
        ));
    }

    #[test]
    fn test_parse_parameter_without_equal_sign() {
        assert!(request_parser::parse_query_parameters("enabled").is_err());
    }

    #[test]
    fn test_parse_empty_key() {
        assert!(request_parser::parse_query_parameters("=hello").is_err());
    }

    #[test]
    fn test_parse_empty_value() {
        assert!(request_parser::parse_query_parameters("name=").is_err());
    }

    #[test]
    fn test_parse_empty_parameter_between_separators() {
        assert!(request_parser::parse_query_parameters("name=john&&page=2").is_err());
    }

    #[test]
    fn test_parse_trailing_separator() {
        assert!(request_parser::parse_query_parameters("name=john&").is_err());
    }

    #[test]
    fn test_parse_leading_separator() {
        assert!(request_parser::parse_query_parameters("&name=john").is_err());
    }
}

#[cfg(test)]
mod tests_uri_query {
    use super::*;

    #[test]
    fn test_valid_simple_query() {
        assert!(request_parser::is_valid_uri_query("name=john").is_ok());
    }

    #[test]
    fn test_valid_multiple_parameters() {
        assert!(request_parser::is_valid_uri_query("name=john&page=2").is_ok());
    }

    #[test]
    fn test_valid_unreserved_characters() {
        assert!(request_parser::is_valid_uri_query("a-z_A-Z-09.~").is_ok());
    }

    #[test]
    fn test_valid_sub_delimiters() {
        assert!(request_parser::is_valid_uri_query("!$&'()*+,;=").is_ok());
    }

    #[test]
    fn test_valid_colon_and_at_sign() {
        assert!(request_parser::is_valid_uri_query("user:name@example").is_ok());
    }

    #[test]
    fn test_valid_slash() {
        assert!(request_parser::is_valid_uri_query("path=/users/profile").is_ok());
    }

    #[test]
    fn test_valid_question_mark() {
        assert!(request_parser::is_valid_uri_query("q=hello?world").is_ok());
    }

    #[test]
    fn test_valid_percent_encoding() {
        assert!(request_parser::is_valid_uri_query("q=hello%20world").is_ok());
    }

    #[test]
    fn test_valid_percent_encoding_lowercase_hex() {
        assert!(request_parser::is_valid_uri_query("q=%2f").is_ok());
    }

    #[test]
    fn test_valid_encoded_slash() {
        assert!(request_parser::is_valid_uri_query("path=%2Fusers").is_ok());
    }

    #[test]
    fn test_invalid_incomplete_percent_encoding() {
        assert!(request_parser::is_valid_uri_query("q=%").is_err());
    }

    #[test]
    fn test_invalid_percent_encoding_one_digit() {
        assert!(request_parser::is_valid_uri_query("q=%2").is_err());
    }

    #[test]
    fn test_invalid_percent_encoding_non_hex() {
        assert!(request_parser::is_valid_uri_query("q=%GG").is_err());
    }

    #[test]
    fn test_invalid_percent_encoding_partial_hex() {
        assert!(request_parser::is_valid_uri_query("q=%2G").is_err());
    }

    #[test]
    fn test_invalid_raw_space() {
        assert!(request_parser::is_valid_uri_query("q=hello world").is_err());
    }

    #[test]
    fn test_invalid_fragment_character() {
        assert!(request_parser::is_valid_uri_query("q=hello#world").is_err());
    }

    #[test]
    fn test_invalid_backslash() {
        assert!(request_parser::is_valid_uri_query("q=hello\\world").is_err());
    }

    #[test]
    fn test_invalid_raw_non_ascii() {
        assert!(request_parser::is_valid_uri_query("q=שלום").is_err());
    }
}

#[cfg(test)]
mod tests_valid_parameter {
    use super::*;

    #[test]
    fn test_valid_parameter() {
        assert!(request_parser::is_valid_parameter("name", "john").is_ok());
    }

    #[test]
    fn test_valid_parameter_with_numeric_value() {
        assert!(request_parser::is_valid_parameter("page", "123").is_ok());
    }

    #[test]
    fn test_valid_parameter_with_encoded_value() {
        assert!(request_parser::is_valid_parameter("q", "hello%20world").is_ok());
    }

    #[test]
    fn test_invalid_empty_key() {
        assert!(request_parser::is_valid_parameter("", "john").is_err());
    }

    #[test]
    fn test_invalid_empty_value() {
        assert!(request_parser::is_valid_parameter("name", "").is_err());
    }

    #[test]
    fn test_invalid_empty_key_and_value() {
        assert!(request_parser::is_valid_parameter("", "").is_err());
    }
}
