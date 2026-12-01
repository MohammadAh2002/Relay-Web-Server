use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::http_parser;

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
