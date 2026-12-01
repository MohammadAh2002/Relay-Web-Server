use crate::helpers::response;
use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::response_builder;
use std::collections::HashSet;

#[cfg(test)]
mod tests_build_body_function {
    use super::*;

    #[test]
    fn test_success_build_body_allowed_status() {
        // Tests the `body_allowed_list.contains` true branch
        for status in [
            HttpStatus::Ok,
            HttpStatus::Created,
            HttpStatus::BadRequest,
            HttpStatus::NotFound,
            HttpStatus::InternalServerError,
        ] {
            let response = response(status, HashSet::new(), Some(b"body".to_vec()));
            let result = response_builder::build_body(&response);
            assert!(result.is_some());
        }
    }

    #[test]
    fn test_success_build_body_returns_none_for_disallowed_status() {
        // Tests the else branch: Default status isn't in the allow-list
        let response = response(HttpStatus::Default, HashSet::new(), Some(b"body".to_vec()));
        let result = response_builder::build_body(&response);
        assert!(result.is_none());
    }

    #[test]
    fn test_success_build_body_with_none_body() {
        // body: None -> as_deref()? returns None from the whole function
        let response = response(HttpStatus::Ok, HashSet::new(), None);
        let result = response_builder::build_body(&response);
        assert!(result.is_none());
    }
}
