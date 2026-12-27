use rand::Rng;
use crate::http::enums::{RangeExtractionError, RangeParseError, HttpStatus};
use crate::http::models::{ByteRange, ExtractedRange, HttpHeader, HttpRequest, HttpResponse};
use crate::http::content_type::{
    insert_content_type,
    content_type_for,
};


pub fn handle_range_request(
    response: &mut HttpResponse,
    request: &HttpRequest,
    uri: &str,
    body: &[u8],
) -> bool {
    let Some(range_header) = request
        .headers
        .iter()
        .find(|header| header.key.eq_ignore_ascii_case("range"))
    else {
        return false;
    };

    match validate_and_parse_range_header(&range_header.value) {
        Ok(ranges) => match extract_ranges(body, &ranges) {
            Ok(extracted_ranges) => {
                if extracted_ranges.len() == 1 {
                    let range = &extracted_ranges[0];
                    build_single_range_response(response, uri, body, range);
                } else {
                    build_multipart_range_response(
                        response,
                        uri,
                        body,
                        &extracted_ranges,
                    );
                }

                true
            }

            Err(RangeExtractionError::Unsatisfiable) => {
                build_range_not_satisfiable_response(response, body);
                true
            }
        },

        Err(RangeParseError::InvalidSyntax)
        | Err(RangeParseError::UnsupportedUnit) => false,
    }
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