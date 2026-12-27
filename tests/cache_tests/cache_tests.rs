use crate::helpers::{
    capture_response, create_temp_static_file, get_header_value, has_header, headers, request,
};
use relay_web_server::handlers::static_files_handler::{
    handel_static_file_request, handle_get_request,
};
use relay_web_server::http::cache::{handle_cache_request, if_none_match_matches};
use relay_web_server::http::enums::{HttpMethod, HttpStatus};
use relay_web_server::http::models::HttpResponse;
use relay_web_server::http::response_builder::insert_common_headers;
use std::collections::HashSet;
use std::time::{Duration, SystemTime};
use tempfile::NamedTempFile;

fn static_path(file: &NamedTempFile) -> String {
    format!(
        "/staticfile/{}",
        file.path().file_name().unwrap().to_string_lossy()
    )
}

fn run_cache_request(
    file: &NamedTempFile,
    uri: &str,
    request_headers: &[(&str, &str)],
) -> (HttpResponse, bool) {
    let body = std::fs::read(file.path()).unwrap();
    let request = request(HttpMethod::GET, uri, headers(request_headers), None);

    let mut response = HttpResponse::new();
    response.status = HttpStatus::Ok;
    insert_common_headers(&mut response);

    let handled = handle_cache_request(&mut response, &request, uri, &body);

    (response, handled)
}

#[cfg(test)]
mod tests_etag_generation {
    use super::*;

    #[test]
    fn test_first_request_generates_etag_and_last_modified() {
        let (file, uri) = create_temp_static_file(b"cache test content");

        let (response, handled) = run_cache_request(&file, &uri, &[]);

        assert!(!handled);
        assert_eq!(response.status, HttpStatus::Ok);

        let etag = get_header_value(&response, "ETag").unwrap();
        assert!(etag.starts_with('"') && etag.ends_with('"'));
        assert_eq!(etag.len(), 66); // quotes + 64 hex characters

        assert!(has_header(&response, "Last-Modified"));
    }

    #[test]
    fn test_second_request_reuses_cached_etag() {
        let (file, uri) = create_temp_static_file(b"unchanged content");

        let (first, _) = run_cache_request(&file, &uri, &[]);
        let (second, _) = run_cache_request(&file, &uri, &[]);

        assert_eq!(
            get_header_value(&first, "ETag"),
            get_header_value(&second, "ETag")
        );
    }

    #[test]
    fn test_file_size_change_generates_new_etag() {
        let (file, uri) = create_temp_static_file(b"short");

        let (first, _) = run_cache_request(&file, &uri, &[]);

        std::fs::write(file.path(), b"much longer content now").unwrap();

        let (second, _) = run_cache_request(&file, &uri, &[]);

        assert_ne!(
            get_header_value(&first, "ETag"),
            get_header_value(&second, "ETag")
        );
    }

    #[test]
    fn test_modification_time_change_generates_new_etag() {
        let (file, uri) = create_temp_static_file(b"aaaa");

        let (first, _) = run_cache_request(&file, &uri, &[]);
        let first_modified = std::fs::metadata(file.path()).unwrap().modified().unwrap();

        // Same-size rewrite: keeps file_size identical so only the mtime
        // change can invalidate the cached ETag.
        let mut attempts = 0;
        loop {
            std::thread::sleep(Duration::from_millis(10));
            std::fs::write(file.path(), b"bbbb").unwrap();

            if std::fs::metadata(file.path()).unwrap().modified().unwrap() != first_modified {
                break;
            }

            attempts += 1;
            assert!(attempts < 50, "file mtime did not change after rewrites");
        }

        let (second, _) = run_cache_request(&file, &uri, &[]);

        assert_ne!(
            get_header_value(&first, "ETag"),
            get_header_value(&second, "ETag")
        );
    }
}

#[cfg(test)]
mod tests_if_none_match {
    use super::*;

    #[test]
    fn test_matching_if_none_match_returns_304() {
        let (file, uri) = create_temp_static_file(b"etag body");

        let (first, _) = run_cache_request(&file, &uri, &[]);
        let etag = get_header_value(&first, "ETag").unwrap();

        let (response, handled) = run_cache_request(&file, &uri, &[("If-None-Match", &etag)]);

        assert!(handled);
        assert_eq!(response.status, HttpStatus::NotModified);
        assert_eq!(get_header_value(&response, "ETag").unwrap(), etag);
        assert!(has_header(&response, "Last-Modified"));
        assert!(response.body.is_none());
    }

    #[test]
    fn test_nonmatching_if_none_match_continues_normal_processing() {
        let (file, uri) = create_temp_static_file(b"full body");
        let body = std::fs::read(file.path()).unwrap();

        let request = request(
            HttpMethod::GET,
            &uri,
            headers(&[("If-None-Match", "\"bogus-etag\"")]),
            None,
        );

        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);

        handle_get_request(&mut response, &request, &uri, &body);

        assert_eq!(response.status, HttpStatus::Ok);
        assert_eq!(response.body, Some(body));
        assert!(has_header(&response, "Content-Length"));
    }

    #[test]
    fn test_multiple_etags_one_matches_returns_304() {
        let (file, uri) = create_temp_static_file(b"multi etag body");

        let (first, _) = run_cache_request(&file, &uri, &[]);
        let etag = get_header_value(&first, "ETag").unwrap();

        let header_value = format!("\"bogus1\", \"bogus2\", {etag}");
        let (response, handled) =
            run_cache_request(&file, &uri, &[("If-None-Match", &header_value)]);

        assert!(handled);
        assert_eq!(response.status, HttpStatus::NotModified);
    }

    #[test]
    fn test_wildcard_if_none_match_returns_304() {
        let (file, uri) = create_temp_static_file(b"wildcard body");

        let (response, handled) = run_cache_request(&file, &uri, &[("If-None-Match", "*")]);

        assert!(handled);
        assert_eq!(response.status, HttpStatus::NotModified);
    }
}

#[cfg(test)]
mod tests_if_none_match_matches {
    use super::*;

    #[test]
    fn test_single_match() {
        assert!(if_none_match_matches("\"abc\"", "\"abc\""));
        assert!(if_none_match_matches("  \"abc\"  ", "\"abc\""));
    }

    #[test]
    fn test_single_nonmatch() {
        assert!(!if_none_match_matches("\"abc\"", "\"xyz\""));
    }

    #[test]
    fn test_list_with_match() {
        assert!(if_none_match_matches(
            "\"a\", \"b\", \"abc\"",
            "\"abc\""
        ));
    }

    #[test]
    fn test_comma_inside_quotes_not_split() {
        // "a,b" is a single opaque tag — the comma must not create extra candidates
        assert!(if_none_match_matches("\"a,b\", \"abc\"", "\"abc\""));
        assert!(!if_none_match_matches("\"a,b\"", "\"b\""));
        // An unclosed quote swallows the rest, so the trailing tag is not a candidate
        assert!(!if_none_match_matches("\"unclosed, \"abc\"", "\"abc\""));
    }

    #[test]
    fn test_weak_etag_does_not_match() {
        // Strict comparison only — W/ prefix is not stripped
        assert!(!if_none_match_matches("W/\"abc\"", "\"abc\""));
    }
}

#[cfg(test)]
mod tests_if_modified_since {
    use super::*;

    #[test]
    fn test_matching_if_modified_since_returns_304() {
        let (file, uri) = create_temp_static_file(b"dated body");

        let (first, _) = run_cache_request(&file, &uri, &[]);
        let last_modified = get_header_value(&first, "Last-Modified").unwrap();

        let (response, handled) =
            run_cache_request(&file, &uri, &[("If-Modified-Since", &last_modified)]);

        assert!(handled);
        assert_eq!(response.status, HttpStatus::NotModified);
    }

    #[test]
    fn test_future_if_modified_since_returns_304() {
        let (file, uri) = create_temp_static_file(b"dated body");

        let future = httpdate::fmt_http_date(SystemTime::now() + Duration::from_secs(3600));
        let (response, handled) =
            run_cache_request(&file, &uri, &[("If-Modified-Since", &future)]);

        assert!(handled);
        assert_eq!(response.status, HttpStatus::NotModified);
    }

    #[test]
    fn test_stale_if_modified_since_continues_normal_processing() {
        let (file, uri) = create_temp_static_file(b"dated body");

        let past = httpdate::fmt_http_date(SystemTime::UNIX_EPOCH);
        let (response, handled) =
            run_cache_request(&file, &uri, &[("If-Modified-Since", &past)]);

        assert!(!handled);
        assert_eq!(response.status, HttpStatus::Ok);
    }

    #[test]
    fn test_invalid_if_modified_since_is_ignored() {
        let (file, uri) = create_temp_static_file(b"dated body");

        let (response, handled) =
            run_cache_request(&file, &uri, &[("If-Modified-Since", "not a date")]);

        assert!(!handled);
        assert_eq!(response.status, HttpStatus::Ok);
    }
}

#[cfg(test)]
mod tests_conditional_precedence {
    use super::*;

    #[test]
    fn test_if_none_match_takes_precedence_over_if_modified_since() {
        let (file, uri) = create_temp_static_file(b"precedence body");

        // If-None-Match doesn't match but If-Modified-Since is satisfied —
        // If-Modified-Since must be ignored (RFC 9110: INM evaluated first).
        let future = httpdate::fmt_http_date(SystemTime::now() + Duration::from_secs(3600));
        let (response, handled) = run_cache_request(
            &file,
            &uri,
            &[
                ("If-None-Match", "\"bogus-etag\""),
                ("If-Modified-Since", &future),
            ],
        );

        assert!(!handled);
        assert_eq!(response.status, HttpStatus::Ok);
    }

    #[test]
    fn test_matching_if_none_match_with_stale_if_modified_since_returns_304() {
        let (file, uri) = create_temp_static_file(b"precedence body");

        let (first, _) = run_cache_request(&file, &uri, &[]);
        let etag = get_header_value(&first, "ETag").unwrap();

        let past = httpdate::fmt_http_date(SystemTime::UNIX_EPOCH);
        let (response, handled) = run_cache_request(
            &file,
            &uri,
            &[("If-None-Match", &etag), ("If-Modified-Since", &past)],
        );

        assert!(handled);
        assert_eq!(response.status, HttpStatus::NotModified);
    }
}

#[cfg(test)]
mod tests_cache_error_flow {
    use super::*;

    fn run_cache_request_for_uri(uri: &str) -> (HttpResponse, bool) {
        let request = request(HttpMethod::GET, uri, HashSet::new(), None);

        let mut response = HttpResponse::new();
        response.status = HttpStatus::Ok;
        insert_common_headers(&mut response);

        let handled = handle_cache_request(&mut response, &request, uri, b"body");

        (response, handled)
    }

    #[test]
    fn test_missing_file_returns_500() {
        let (response, handled) =
            run_cache_request_for_uri("static_files/definitely-missing-file.xyz");

        assert!(handled);
        assert_eq!(response.status, HttpStatus::InternalServerError);
        assert_eq!(
            get_header_value(&response, "Content-Length").unwrap(),
            "0"
        );
        assert!(response.body.is_none());
    }

    #[test]
    fn test_traversal_uri_returns_500() {
        let (response, handled) = run_cache_request_for_uri("../outside.txt");

        assert!(handled);
        assert_eq!(response.status, HttpStatus::InternalServerError);
    }
}

#[cfg(test)]
mod tests_end_to_end_304 {
    use super::*;

    #[test]
    fn test_304_response_has_no_body_and_retains_cache_headers() {
        let (file, _uri) = create_temp_static_file(b"end-to-end 304 body content");
        let path = static_path(&file);

        let first = capture_response(|stream| {
            handel_static_file_request(
                &path,
                stream,
                &request(HttpMethod::GET, &path, HashSet::new(), None),
            )
        });

        assert!(first.starts_with("HTTP/1.1 200 OK\r\n"));
        let etag = first
            .lines()
            .find(|line| line.starts_with("ETag: "))
            .map(|line| line.trim_start_matches("ETag: ").trim().to_string())
            .unwrap();

        let second = capture_response(|stream| {
            handel_static_file_request(
                &path,
                stream,
                &request(
                    HttpMethod::GET,
                    &path,
                    headers(&[("If-None-Match", &etag)]),
                    None,
                ),
            )
        });

        assert!(second.starts_with("HTTP/1.1 304 Not Modified\r\n"));
        assert!(second.contains(&format!("ETag: {etag}\r\n")));
        assert!(second.contains("Last-Modified: "));
        assert!(second.ends_with("\r\n\r\n"));
        assert!(!second.contains("end-to-end 304 body content"));
    }
}
