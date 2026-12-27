use crate::helpers::{
    assert_response_headers, capture_response, create_byte_range, create_extracted_range,
    get_header_value, has_header, headers, request,
};
use relay_web_server::handlers::static_files_handler::{
    build_head_response, handel_static_file_request, handle_get_request, initialize_response,
    resolve_file_uri, send_full_body,
};
use relay_web_server::http::content_type::{content_type_for, insert_content_type};
use relay_web_server::http::enums::{HttpMethod, HttpStatus, RangeParseError};
use relay_web_server::http::models::HttpResponse;
use relay_web_server::http::range::{
    build_multipart_range_response, build_range_not_satisfiable_response,
    build_single_range_response, extract_ranges, generate_boundary,
    validate_and_parse_range_header,
};
use relay_web_server::http::response_builder::insert_common_headers;
use std::collections::HashSet;

fn static_file_response(path: &str) -> String {
    capture_response(|stream| {
        handel_static_file_request(
            path,
            stream,
            &request(
                HttpMethod::GET,
                "/staticfile/main.html",
                HashSet::new(),
                None,
            ),
        )
    })
}

fn static_file_response_with_method(path: &str, method: HttpMethod) -> String {
    capture_response(|stream| {
        handel_static_file_request(
            path,
            stream,
            &request(method, "/staticfile/main.html", HashSet::new(), None),
        )
    })
}

#[cfg(test)]
mod tests_static_files_handler_function {
    use super::*;

    #[test]
    fn test_static_file_request_index_without_trailing_slash() {
        let written = static_file_response("/staticfile");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("Content-Length: "));
        assert!(written.contains("<title>Relay | Rust Web Server</title>"));
    }

    #[test]
    fn test_static_file_request_index_with_trailing_slash() {
        let written = static_file_response("/staticfile/");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>Relay | Rust Web Server</title>"));
    }

    #[test]
    fn test_static_file_request_existing_file() {
        let written = static_file_response("/staticfile/main.html");

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>Relay | Rust Web Server</title>"));
    }

    #[test]
    fn test_static_file_request_missing_file_returns_404_page() {
        let written = static_file_response("/staticfile/wrong.html");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>404 | Relay</title>"));
    }

    #[test]
    fn test_static_file_request_non_staticfile_path_returns_404() {
        let written = static_file_response("/other/path");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("<title>404 | Relay</title>"));

        let written = static_file_response("");

        assert!(written.starts_with("HTTP/1.1 404 Not Found\r\n"));
    }

    #[test]
    fn test_static_file_head_request_returns_headers_without_body() {
        let written = static_file_response_with_method("/staticfile/main.html", HttpMethod::HEAD);

        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(written.contains("Content-Length: "));
        assert!(!written.contains("<title>Relay | Rust Web Server</title>"));
        assert!(written.ends_with("\r\n\r\n"));
    }

    #[test]
    fn test_static_file_request_rejects_directory_traversal() {
        for path in [
            "/staticfile/../main.html",
            "/staticfile/../../Cargo.toml",
            "/staticfile/%2e%2e/main.html",
        ] {
            let written = static_file_response(path);

            assert!(
                written.starts_with("HTTP/1.1 404 Not Found\r\n"),
                "expected 404 for {path}"
            );
            assert!(
                written.contains("<title>404 | Relay</title>"),
                "expected 404 page for {path}"
            );
        }
    }
}

#[cfg(test)]
mod tests_content_type_for {
    use super::*;

    #[test]
    fn test_html_files() {
        assert_eq!(content_type_for("file.html"), "text/html; charset=utf-8");
        assert_eq!(content_type_for("file.htm"), "text/html; charset=utf-8");
        assert_eq!(content_type_for("file.HTML"), "text/html; charset=utf-8");
    }

    #[test]
    fn test_css_files() {
        assert_eq!(content_type_for("style.css"), "text/css; charset=utf-8");
        assert_eq!(content_type_for("style.CSS"), "text/css; charset=utf-8");
    }

    #[test]
    fn test_javascript_files() {
        assert_eq!(
            content_type_for("script.js"),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(
            content_type_for("module.mjs"),
            "text/javascript; charset=utf-8"
        );
    }

    #[test]
    fn test_json_files() {
        assert_eq!(content_type_for("data.json"), "application/json");
    }

    #[test]
    fn test_image_files() {
        assert_eq!(content_type_for("image.png"), "image/png");
        assert_eq!(content_type_for("image.jpg"), "image/jpeg");
        assert_eq!(content_type_for("image.jpeg"), "image/jpeg");
        assert_eq!(content_type_for("image.gif"), "image/gif");
        assert_eq!(content_type_for("image.svg"), "image/svg+xml");
        assert_eq!(content_type_for("favicon.ico"), "image/x-icon");
    }

    #[test]
    fn test_text_files() {
        assert_eq!(content_type_for("readme.txt"), "text/plain; charset=utf-8");
    }

    #[test]
    fn test_unknown_extension() {
        assert_eq!(content_type_for("file.xyz"), "application/octet-stream");
    }

    #[test]
    fn test_no_extension() {
        assert_eq!(content_type_for("file"), "application/octet-stream");
    }
}

#[cfg(test)]
mod tests_resolve_file_uri {
    use super::*;

    #[test]
    fn test_index_without_slash() {
        assert_eq!(resolve_file_uri("/staticfile"), "static_files/main.html");
    }

    #[test]
    fn test_index_with_slash() {
        assert_eq!(resolve_file_uri("/staticfile/"), "static_files/main.html");
    }

    #[test]
    fn test_file_path() {
        assert_eq!(
            resolve_file_uri("/staticfile/test.html"),
            "static_files/test.html"
        );
    }

    #[test]
    fn test_leading_slash() {
        assert_eq!(
            resolve_file_uri("/staticfile//test.html"),
            "static_files/test.html"
        );
    }

    #[test]
    fn test_non_staticfile_path() {
        assert_eq!(resolve_file_uri("/other/path"), "");
    }

    #[test]
    fn test_empty_path() {
        assert_eq!(resolve_file_uri(""), "");
    }
}

#[cfg(test)]
mod tests_validate_and_parse_range_header {
    use super::*;

    #[test]
    fn test_valid_single_range() {
        let result = validate_and_parse_range_header("bytes=0-499");
        assert!(result.is_ok());
        let ranges = result.unwrap();
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].start, Some(0));
        assert_eq!(ranges[0].end, Some(499));
    }

    #[test]
    fn test_valid_start_only() {
        let result = validate_and_parse_range_header("bytes=500-");
        assert!(result.is_ok());
        let ranges = result.unwrap();
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].start, Some(500));
        assert_eq!(ranges[0].end, None);
    }

    #[test]
    fn test_valid_suffix() {
        let result = validate_and_parse_range_header("bytes=-500");
        assert!(result.is_ok());
        let ranges = result.unwrap();
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].start, None);
        assert_eq!(ranges[0].end, Some(500));
    }

    #[test]
    fn test_multiple_ranges() {
        let result = validate_and_parse_range_header("bytes=0-50,100-150");
        assert!(result.is_ok());
        let ranges = result.unwrap();
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].start, Some(0));
        assert_eq!(ranges[0].end, Some(50));
        assert_eq!(ranges[1].start, Some(100));
        assert_eq!(ranges[1].end, Some(150));
    }

    #[test]
    fn test_invalid_unit() {
        let result = validate_and_parse_range_header("bits=0-499");
        assert_eq!(result, Err(RangeParseError::UnsupportedUnit));
    }

    #[test]
    fn test_empty_ranges() {
        let result = validate_and_parse_range_header("bytes=");
        assert_eq!(result, Err(RangeParseError::InvalidSyntax));
    }

    #[test]
    fn test_double_dash() {
        let result = validate_and_parse_range_header("bytes=0-499-");
        assert_eq!(result, Err(RangeParseError::InvalidSyntax));
    }

    #[test]
    fn test_end_before_start() {
        let result = validate_and_parse_range_header("bytes=499-0");
        assert_eq!(result, Err(RangeParseError::InvalidSyntax));
    }

    #[test]
    fn test_empty_range() {
        let result = validate_and_parse_range_header("bytes=-");
        assert_eq!(result, Err(RangeParseError::InvalidSyntax));
    }

    #[test]
    fn test_whitespace() {
        let result = validate_and_parse_range_header("  bytes=0-499  ");
        assert!(result.is_ok());
    }
}

#[cfg(test)]
mod tests_extract_ranges {
    use super::*;

    #[test]
    fn test_explicit_start_end() {
        let body = b"Hello, World!";
        let ranges = vec![create_byte_range(Some(0), Some(4))];
        let result = extract_ranges(body, &ranges);
        assert!(result.is_ok());
        let extracted = result.unwrap();
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].start, 0);
        assert_eq!(extracted[0].end, 4);
        assert_eq!(extracted[0].data, b"Hello");
    }

    #[test]
    fn test_start_only() {
        let body = b"Hello, World!";
        let ranges = vec![create_byte_range(Some(7), None)];
        let result = extract_ranges(body, &ranges);
        assert!(result.is_ok());
        let extracted = result.unwrap();
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].start, 7);
        assert_eq!(extracted[0].end, 12);
        assert_eq!(extracted[0].data, b"World!");
    }

    #[test]
    fn test_suffix() {
        let body = b"Hello, World!";
        let ranges = vec![create_byte_range(None, Some(6))];
        let result = extract_ranges(body, &ranges);
        assert!(result.is_ok());
        let extracted = result.unwrap();
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].start, 7);
        assert_eq!(extracted[0].end, 12);
        assert_eq!(extracted[0].data, b"World!");
    }

    #[test]
    fn test_clamp_to_file_size() {
        let body = b"Hello";
        let ranges = vec![create_byte_range(Some(0), Some(100))];
        let result = extract_ranges(body, &ranges);
        assert!(result.is_ok());
        let extracted = result.unwrap();
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].start, 0);
        assert_eq!(extracted[0].end, 4);
        assert_eq!(extracted[0].data, b"Hello");
    }

    #[test]
    fn test_unsatisfiable() {
        let body = b"Hello";
        let ranges = vec![create_byte_range(Some(100), Some(200))];
        let result = extract_ranges(body, &ranges);
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_file() {
        let body = b"";
        let ranges = vec![create_byte_range(Some(0), Some(0))];
        let result = extract_ranges(body, &ranges);
        assert!(result.is_err());
    }

    #[test]
    fn test_multiple() {
        let body = b"Hello, World!";
        let ranges = vec![
            create_byte_range(Some(0), Some(4)),
            create_byte_range(Some(7), Some(11)),
        ];
        let result = extract_ranges(body, &ranges);
        assert!(result.is_ok());
        let extracted = result.unwrap();
        assert_eq!(extracted.len(), 2);
        assert_eq!(extracted[0].data, b"Hello");
        assert_eq!(extracted[1].data, b"World");
    }
}

#[cfg(test)]
mod tests_initialize_response {
    use super::*;

    #[test]
    fn test_ok_status() {
        let mut response = initialize_response(HttpStatus::Ok);
        insert_common_headers(&mut response);
        assert_eq!(response.status, HttpStatus::Ok);
        assert!(has_header(&response, "source"));
        assert!(has_header(&response, "Accept-Ranges"));
    }

    #[test]
    fn test_not_found_status() {
        let mut response = initialize_response(HttpStatus::NotFound);
        insert_common_headers(&mut response);
        assert_eq!(response.status, HttpStatus::NotFound);
        assert!(has_header(&response, "source"));
        assert!(has_header(&response, "Accept-Ranges"));
    }
}

#[cfg(test)]
mod tests_insert_common_headers {
    use super::*;

    #[test]
    fn test_insert_common_headers() {
        let mut response = HttpResponse::new();
        insert_common_headers(&mut response);
        assert!(has_header(&response, "source"));
        assert!(has_header(&response, "Accept-Ranges"));
        assert!(has_header(&response, "Support-Caching"));
    }
}

#[cfg(test)]
mod tests_send_full_body {
    use super::*;

    #[test]
    fn test_send_full_body() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let body = b"Hello, World!";
        send_full_body(&mut response, "test.html", body);
        assert_response_headers(
            &response,
            HttpStatus::Ok,
            &["Content-Type", "Content-Length"],
        );
        assert_eq!(response.body, Some(body.to_vec()));
    }
}

#[cfg(test)]
mod tests_build_head_response {
    use super::*;

    #[test]
    fn test_head_response() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let body = b"Hello, World!";
        build_head_response(&mut response, "test.html", body);
        assert_response_headers(
            &response,
            HttpStatus::Ok,
            &["Content-Type", "Content-Length"],
        );
        assert_eq!(response.body, None);
    }
}

#[cfg(test)]
mod tests_build_single_range_response {
    use super::*;

    #[test]
    fn test_single_range() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let body = b"Hello, World!";
        let range = create_extracted_range(0, 4, b"Hello");
        build_single_range_response(&mut response, "test.html", body, &range);
        assert_response_headers(
            &response,
            HttpStatus::PartialContent,
            &["Content-Range", "Content-Length"],
        );
        assert_eq!(response.body, Some(b"Hello".to_vec()));
    }
}

#[cfg(test)]
mod tests_build_range_not_satisfiable_response {
    use super::*;

    #[test]
    fn test_range_not_satisfiable() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let body = b"Hello, World!";
        build_range_not_satisfiable_response(&mut response, body);
        assert_response_headers(
            &response,
            HttpStatus::RangeNotSatisfiable,
            &["Content-Range", "Content-Length"],
        );
        assert_eq!(response.body, None);
    }
}

#[cfg(test)]
mod tests_generate_boundary {
    use super::*;

    #[test]
    fn test_boundary_uniqueness() {
        let body = b"Hello, World!";
        let boundary = generate_boundary(body);
        assert!(
            !body
                .windows(boundary.len())
                .any(|window| window == boundary.as_bytes())
        );
        assert!(boundary.starts_with("relay_boundary_"));
    }
}

#[cfg(test)]
mod tests_build_multipart_range_response {
    use super::*;

    #[test]
    fn test_multipart_range() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let body = b"Hello, World!";
        let ranges = vec![
            create_extracted_range(0, 4, b"Hello"),
            create_extracted_range(7, 11, b"World"),
        ];
        build_multipart_range_response(&mut response, "test.html", body, &ranges);
        assert_eq!(response.status, HttpStatus::PartialContent);
        assert!(has_header(&response, "Content-Type"));
        let content_type = get_header_value(&response, "Content-Type").unwrap();
        assert!(content_type.contains("multipart/byteranges"));
        assert!(content_type.contains("boundary="));
        assert!(response.body.is_some());
    }
}

#[cfg(test)]
mod tests_handle_get_request {
    use super::*;

    #[test]
    fn test_without_range_header() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let request = request(
            HttpMethod::GET,
            "/staticfile/main.html",
            HashSet::new(),
            None,
        );
        let body = b"Hello, World!";
        handle_get_request(&mut response, &request, "static_files/main.html", body);
        assert_eq!(response.status, HttpStatus::Ok);
        assert_eq!(response.body, Some(body.to_vec()));
    }

    #[test]
    fn test_with_valid_range() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let headers = headers(&[("Range", "bytes=0-4")]);
        let request = request(HttpMethod::GET, "/staticfile/main.html", headers, None);
        let body = b"Hello, World!";
        handle_get_request(&mut response, &request, "static_files/main.html", body);
        assert_eq!(response.status, HttpStatus::PartialContent);
    }

    #[test]
    fn test_with_invalid_range() {
        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);
        let headers = headers(&[("Range", "bytes=invalid")]);
        let request = request(HttpMethod::GET, "/staticfile/main.html", headers, None);
        let body = b"Hello, World!";
        handle_get_request(&mut response, &request, "static_files/main.html", body);
        assert_eq!(response.status, HttpStatus::Ok);
        assert_eq!(response.body, Some(body.to_vec()));
    }
}

#[cfg(test)]
mod tests_insert_content_type {
    use super::*;

    #[test]
    fn test_insert_content_type() {
        let mut response = HttpResponse::new();
        insert_content_type(&mut response, "test.html");
        assert!(has_header(&response, "Content-Type"));
        let content_type = get_header_value(&response, "Content-Type").unwrap();
        assert_eq!(content_type, "text/html; charset=utf-8");
    }
}
