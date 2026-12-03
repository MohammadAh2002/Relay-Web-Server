use crate::helpers::header;
use relay_web_server::http::response_builder;
use std::collections::HashSet;

#[cfg(test)]
mod tests_build_headers_function {
    use super::*;

    #[test]
    fn test_success_build_headers() {
        let mut headers = HashSet::new();
        headers.insert(header("Host", "localhost"));
        headers.insert(header("Content-Type", "application/json"));

        let result = response_builder::build_headers(&headers);

        assert!(result.is_ok());

        let list = result.ok().unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.contains(&"Host: localhost".to_string()));
        assert!(list.contains(&"Content-Type: application/json".to_string()));
    }

    #[test]
    fn test_success_build_headers_empty_set() {
        let headers = HashSet::new();

        let result = response_builder::build_headers(&headers);

        assert!(result.is_ok());
        assert!(result.ok().unwrap().is_empty());
    }

    #[test]
    fn test_fail_build_headers_invalid_header_name() {
        let mut headers = HashSet::new();
        headers.insert(header("Bad Header", "value"));

        let result = response_builder::build_headers(&headers);

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_build_headers_crlf_injection() {
        let mut headers = HashSet::new();
        headers.insert(header("X-Inject", "value\r\nSet-Cookie: hacked"));

        let result = response_builder::build_headers(&headers);

        assert!(result.is_err());
    }

    #[test]
    fn test_fail_build_headers_key_containing_colon() {
        let mut headers = HashSet::new();
        headers.insert(header("Bad:Key", "value"));

        let result = response_builder::build_headers(&headers);

        assert!(result.is_err());
    }
}

#[cfg(test)]
mod tests_validate_header_function {
    use super::*;

    #[test]
    fn test_success_validate_header() {
        let result = response_builder::validate_header("Content-Type: application/json");
        assert!(result.is_ok());
    }

    #[test]
    fn test_success_validate_header_with_special_token_chars() {
        // "!#$%&'*+-.^_`|~" are allowed in header names
        let result = response_builder::validate_header("X-Custom_Header!#$%&'*+-.^_`|~: value");
        assert!(result.is_ok());
    }

    #[test]
    fn test_fail_validate_header_missing_colon() {
        // Tests split_once(':') returning None
        let result = response_builder::validate_header("NoColonHere value");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_empty_key() {
        // Tests `key.is_empty()` guard
        let result = response_builder::validate_header(": value");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_invalid_key_characters() {
        // space and non-ASCII are not valid token chars
        let result = response_builder::validate_header("Bad Header: value");
        assert!(result.is_err());

        let result = response_builder::validate_header("Bäd: value");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_crlf_in_value() {
        // Tests value.contains('\r') || value.contains('\n')
        let result = response_builder::validate_header("X-Test: line1\r\nline2");
        assert!(result.is_err());

        let result = response_builder::validate_header("X-Test: line1\nline2");
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_validate_header_forbidden_control_characters() {
        // Tests bytes < 0x20 (except tab) and 0x7F check
        let result = response_builder::validate_header("X-Test: bad\x01value");
        assert!(result.is_err());

        let result = response_builder::validate_header("X-Test: bad\x7Fvalue");
        assert!(result.is_err());
    }

    #[test]
    fn test_success_validate_header_tab_in_value() {
        // tab (0x09) is explicitly allowed
        let result = response_builder::validate_header("X-Test: col1\tcol2");
        assert!(result.is_ok());
    }
}
