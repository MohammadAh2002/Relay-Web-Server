use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::response_builder;

#[cfg(test)]
mod tests_build_status_line_function {
    use super::*;

    #[test]
    fn test_success_build_status_line_ok() {
        let result = response_builder::build_status_line(&HttpStatus::Ok);
        assert!(result.is_ok());
        assert_eq!(result.ok().unwrap(), "HTTP/1.1 200 OK");
    }

    #[test]
    fn test_success_build_status_line_not_found() {
        let result = response_builder::build_status_line(&HttpStatus::NotFound);
        assert!(result.is_ok());
        assert_eq!(result.ok().unwrap(), "HTTP/1.1 404 Not Found");
    }

    #[test]
    fn test_fail_build_status_line_default_status() {  
        let result = response_builder::build_status_line(&HttpStatus::Default);
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_build_status_line_zero_code_status() {
        let result = response_builder::build_status_line(&HttpStatus::Default);
        assert!(result.is_err());
        assert!(result.err().unwrap().status == HttpStatus::InternalServerError);
    }
}
