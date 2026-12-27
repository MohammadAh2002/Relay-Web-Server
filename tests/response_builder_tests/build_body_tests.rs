use crate::helpers::{headers, response};
use relay_web_server::http::enums::HttpStatus;
use relay_web_server::http::response_builder;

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
            HttpStatus::PartialContent,
        ] {
            let response = response(status, headers(&[]), Some(b"body".to_vec()));
            let result = response_builder::build_body(&response);
            assert!(result.is_some());
        }
    }

    #[test]
    fn test_success_build_body_returns_none_for_disallowed_status() {
        // Tests the else branch: Default status isn't in the allow-list
        let response = response(HttpStatus::Default, headers(&[]), Some(b"body".to_vec()));
        let result = response_builder::build_body(&response);
        assert!(result.is_none());
    }

    #[test]
    fn test_success_build_body_with_none_body() {
        // body: None -> as_deref()? returns None from the whole function
        let response = response(HttpStatus::Ok, headers(&[]), None);
        let result = response_builder::build_body(&response);
        assert!(result.is_none());
    }

    #[test]
    fn test_success_build_body_suppresses_body_for_statuses_without_body() {
        // 304 and 416 must never carry a body, even if one was set on the response
        for status in [HttpStatus::NotModified, HttpStatus::RangeNotSatisfiable] {
            let response = response(status, headers(&[]), Some(b"body".to_vec()));
            let result = response_builder::build_body(&response);
            assert!(result.is_none());
        }
    }
}
