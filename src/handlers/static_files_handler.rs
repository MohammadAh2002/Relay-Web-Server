use std::net::TcpStream;

use crate::http::enums::{HttpMethod, HttpStatus, RangeExtractionError, RangeParseError};
use crate::http::models::{ByteRange, ExtractedRange, HttpHeader, HttpRequest, HttpResponse};
use crate::http::response_writer::write_response;
use crate::webroot::webroothandler::serve_file;
use rand::Rng;

const INDEX_URI: &str = "static_files/main.html";
const NOT_FOUND_URI: &str = "static_files/404.html";

pub fn handel_static_file_request(path: &str, stream: &TcpStream, request: &HttpRequest) { // Main handler for static file requests
    let file_uri = resolve_file_uri(path);

    let (status, uri, body) = match serve_file(&file_uri) {
        Ok(body) => (HttpStatus::Ok, file_uri, body),
        Err(_) => {
            let body = serve_file(NOT_FOUND_URI).unwrap_or_default();
            (HttpStatus::NotFound, NOT_FOUND_URI.to_string(), body)
        }
    };

    let mut response = initialize_response(status);

    match request.method {
        HttpMethod::GET => {
            if response.status == HttpStatus::Ok {
                handle_get_request(&mut response, request, &uri, &body);
            } else {
                send_full_body(&mut response, &uri, &body);
            }
        }
        HttpMethod::HEAD => build_head_response(&mut response, &uri, &body),
        _ => {
            response.status = HttpStatus::BadRequest;
            response.body = None;
        }
    }

    if let Err(error) = write_response(stream, response) {
        eprintln!("Failed to write static file response: {error}");
    }
}

pub fn initialize_response(status: HttpStatus) -> HttpResponse {
    let mut response = HttpResponse::new();

    response.status = status;

    let supports_ranges = response.status == HttpStatus::Ok;

    insert_common_headers(&mut response, supports_ranges);

    response
}
pub fn insert_common_headers(response: &mut HttpResponse, supports_ranges: bool) {
    response.headers.insert(HttpHeader {
        key: "source".to_string(),
        value: "relay_web_server".to_string(),
    });

    if supports_ranges {
        response.headers.insert(HttpHeader {
            key: "Accept-Ranges".to_string(),
            value: "bytes".to_string(),
        });
    }
}

pub fn handle_get_request(response: &mut HttpResponse, request: &HttpRequest, uri: &str, body: &[u8]) { // Handles GET requests with Range header support per RFC 7233
    let Some(range_header) = request
        .headers
        .iter()
        .find(|header| header.key.eq_ignore_ascii_case("range"))
    else {
        return send_full_body(response, uri, body);
    };

    match validate_and_parse_range_header(&range_header.value) {
        Ok(ranges) => match extract_ranges(body, &ranges) {
            Ok(extracted_ranges) => {
                if extracted_ranges.len() == 1 {
                    let range = &extracted_ranges[0];
                    build_single_range_response(response, uri, body, range);
                } else {
                    build_multipart_range_response(response, uri, body, &extracted_ranges);
                }
            }
            Err(RangeExtractionError::Unsatisfiable) => {
                build_range_not_satisfiable_response(response, body);
            }
        },
        Err(RangeParseError::InvalidSyntax) | Err(RangeParseError::UnsupportedUnit) => {
            send_full_body(response, uri, body);
        }
    }
}
pub fn build_head_response(response: &mut HttpResponse, uri: &str, body: &[u8]) {
    insert_content_type(response, uri);

    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: body.len().to_string(),
    });

    response.body = None;
}

pub fn build_single_range_response(
    response: &mut HttpResponse,
    uri: &str,
    body: &[u8],
    range: &ExtractedRange,
) { // Builds 206 Partial Content response for single byte range per RFC 7233
    response.status = HttpStatus::PartialContent;

    insert_content_type(response, uri);

    response.headers.insert(HttpHeader {
        key: "Content-Range".to_string(),
        value: format!("bytes {}-{}/{}", range.start, range.end, body.len()),
    });

    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: range.data.len().to_string(),
    });

    response.body = Some(range.data.clone());
}
pub fn generate_boundary(body: &[u8]) -> String {
    loop {

        let random_number = rand::rng().random::<u64>();
        let boundary = format!("relay_boundary_{random_number}");

        let boundary_exists = body.windows(boundary.len()).any(|window| window == boundary.as_bytes());

        if !boundary_exists {
            return boundary;
        }

    }
}
pub fn build_multipart_range_response(response: &mut HttpResponse, uri: &str, body: &[u8], ranges: &[ExtractedRange]) { // Builds multipart/byteranges response for multiple byte ranges per RFC 7233
    
    let boundary = generate_boundary(body);

    let content_type = content_type_for(uri);

    let mut multipart_body = Vec::new();

    for range in ranges {
        
        let part_headers = format!(
            "--{boundary}\r\n\
             Content-Type: {content_type}\r\n\
             Content-Range: bytes {}-{}/{}\r\n\
             \r\n",
            range.start,
            range.end,
            body.len()
        );

        multipart_body.extend_from_slice(part_headers.as_bytes());
        multipart_body.extend_from_slice(&range.data);
        multipart_body.extend_from_slice(b"\r\n");
    }

    multipart_body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    response.status = HttpStatus::PartialContent;

    response.headers.insert(HttpHeader {
        key: "Content-Type".to_string(),
        value: format!("multipart/byteranges; boundary={boundary}"),
    });
    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: multipart_body.len().to_string(),
    });

    response.body = Some(multipart_body);

}

pub fn send_full_body(response: &mut HttpResponse, uri: &str, body: &[u8]) {
    insert_content_type(response, uri);
    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: body.len().to_string(),
    });
    response.body = Some(body.to_vec());
}
pub fn build_range_not_satisfiable_response(response: &mut HttpResponse, body: &[u8]) {
    
    response.status = HttpStatus::RangeNotSatisfiable;

    response.headers.insert(HttpHeader {
        key: "Content-Range".to_string(),
        value: format!("bytes */{}", body.len()),
    });

    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: "0".to_string(),
    });

    response.body = None;

}
pub fn resolve_file_uri(path: &str) -> String {
    match path.strip_prefix("/staticfile") {
        Some("") | Some("/") => INDEX_URI.to_string(),
        Some(rest) => format!("static_files/{}", rest.trim_start_matches('/')),
        None => String::new(),
    }
}
pub fn insert_content_type(response: &mut HttpResponse, uri: &str) {
    response.headers.insert(HttpHeader {
        key: "Content-Type".to_string(),
        value: content_type_for(uri).to_string(),
    });
}
pub fn content_type_for(uri: &str) -> &'static str {
    
    let extension = uri
    .rsplit('.')
    .next()
    .unwrap_or_default()
    .to_ascii_lowercase();

    match extension.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub fn validate_and_parse_range_header(range_header: &str) -> Result<Vec<ByteRange>, RangeParseError> { // Parses and validates Range header per RFC 7233 section 2.1
    let (unit, ranges) = range_header
        .trim()
        .split_once('=')
        .ok_or(RangeParseError::InvalidSyntax)?;

    if !unit.trim().eq_ignore_ascii_case("bytes") {
        return Err(RangeParseError::UnsupportedUnit);
    }

    if ranges.trim().is_empty() || ranges.contains('=') {
        return Err(RangeParseError::InvalidSyntax);
    }

    let mut parsed_ranges = Vec::new();

    for range in ranges.split(',') {
        let (start, end) = range
            .trim()
            .split_once('-')
            .ok_or(RangeParseError::InvalidSyntax)?;

        if end.contains('-') {
            return Err(RangeParseError::InvalidSyntax);
        }

        let start = if start.is_empty() {
            None
        } else {
            Some(
                start
                    .parse::<u64>()
                    .map_err(|_| RangeParseError::InvalidSyntax)?,
            )
        };

        let end = if end.is_empty() {
            None
        } else {
            Some(
                end.parse::<u64>()
                    .map_err(|_| RangeParseError::InvalidSyntax)?,
            )
        };

        if start.is_none() && end.is_none() {
            return Err(RangeParseError::InvalidSyntax);
        }

        if let (Some(start), Some(end)) = (start, end) {
            if end < start {
                return Err(RangeParseError::InvalidSyntax);
            }
        }

        parsed_ranges.push(ByteRange { start, end });
    }

    Ok(parsed_ranges)
}
pub fn extract_ranges(body: &[u8], ranges: &[ByteRange],) -> Result<Vec<ExtractedRange>, RangeExtractionError> { // Extracts byte ranges from body per RFC 7233 section 2.1
    let file_size = body.len() as u64;
    let mut extracted_ranges: Vec<ExtractedRange> = Vec::new();

    for range in ranges {
        let (start, end) = match (range.start, range.end) {
            // Case 1: Explicit start and end
            (Some(start), Some(end)) => {
                if start >= file_size {
                    continue;
                }

                (start, end.min(file_size - 1))
            }

            // Case 2: Start without an end
            (Some(start), None) => {
                if start >= file_size {
                    continue;
                }

                (start, file_size - 1)
            }

            // Case 3: Suffix range
            (None, Some(suffix_length)) => {
                if suffix_length == 0 || file_size == 0 {
                    continue;
                }

                (file_size.saturating_sub(suffix_length), file_size - 1)
            }

            // Case 4: Both endpoints missing
            (None, None) => {
                unreachable!("Invalid ByteRange reached extract_ranges");
            }
        };

        if end < start {
            continue;
        }

        extracted_ranges.push(ExtractedRange {
            start,
            end,
            data: body[start as usize..=end as usize].to_vec(),
        });
    }

    if extracted_ranges.is_empty() {
        return Err(RangeExtractionError::Unsatisfiable);
    }

    Ok(extracted_ranges)
}