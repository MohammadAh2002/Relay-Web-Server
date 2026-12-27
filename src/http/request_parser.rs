use std::{
    io::{BufReader, prelude::*},
    net::TcpStream,
};

use std::collections::HashSet;

use crate::http::enums::{HttpMethod, HttpParseError};
use crate::http::models::{HttpHeader, HttpRequest, ParsedPath, ParsedRequestBody, QueryParameter};

pub fn parse_request(stream: &TcpStream) -> Result<HttpRequest, HttpParseError> {
    // Parses HTTP request per RFC 7230
    let mut buf_reader: BufReader<&TcpStream> = BufReader::new(stream);

    let (method, request_target, version) = parse_request_line(&mut buf_reader)?;

    let (path, query) = match request_target.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (request_target.as_str(), None),
    };

    let path_segments = parse_uri_path(path)?;

    let query_parameters = match query {
        Some(query) => parse_query_parameters(query)?,
        None => Vec::new(),
    };

    let headers_result: HashSet<HttpHeader> = parse_request_headers(&mut buf_reader)?;

    let content_length = headers_result
        .iter()
        .find(|h| h.key.eq_ignore_ascii_case("Content-Length"));

    let transfer_encoding = headers_result
        .iter()
        .find(|h| h.key.eq_ignore_ascii_case("Transfer-Encoding"));

    if content_length.is_some() && transfer_encoding.is_some() {
        return Err(HttpParseError::ConflictingBodyHeaders);
    }

    let body_size_header = transfer_encoding.or(content_length);

    let body_result: Option<ParsedRequestBody> = match body_size_header {
        Some(header) => parse_request_body(&mut buf_reader, header)?,
        None => None,
    };

    let trailing_slash = path.ends_with('/');
    let parsed_path = ParsedPath::new(path.to_string(), path_segments, trailing_slash);

    let result: HttpRequest = HttpRequest::new(
        method,
        parsed_path,
        query_parameters,
        version,
        headers_result,
        body_result,
    );

    Ok(result)
}

pub fn parse_request_line(
    buf_reader: &mut BufReader<&TcpStream>,
) -> Result<(HttpMethod, String, String), HttpParseError> {
    // Parses HTTP request line per RFC 7230 section 3.1.1
    let mut request_line: String = String::new();

    buf_reader.read_line(&mut request_line)?;

    let mut parts = request_line.split_whitespace();

    let method = parts.next().ok_or(HttpParseError::InvalidRequestLine)?;

    let method: HttpMethod = method.parse()?;

    let path = parts.next().ok_or(HttpParseError::InvalidRequestLine)?;

    let version = parts.next().ok_or(HttpParseError::InvalidRequestLine)?;

    if parts.next().is_some() {
        return Err(HttpParseError::InvalidRequestLine);
    }

    let version = parse_http_version(version)?;

    Ok((method, path.to_string(), version))
}

fn parse_http_version(version: &str) -> Result<String, HttpParseError> {
    let version = version
        .strip_prefix("HTTP/")
        .ok_or(HttpParseError::InvalidRequestLine)?;

    let (major, minor) = version
        .split_once('.')
        .ok_or(HttpParseError::InvalidRequestLine)?;

    if major.is_empty()
        || minor.is_empty()
        || !major.bytes().all(|b| b.is_ascii_digit())
        || !minor.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(HttpParseError::InvalidRequestLine);
    }

    Ok(version.to_string())
}

pub fn parse_request_headers(
    buf_reader: &mut BufReader<&TcpStream>,
) -> Result<HashSet<HttpHeader>, HttpParseError> {
    // Parses HTTP headers per RFC 7230 section 3.2
    let mut headers: HashSet<HttpHeader> = HashSet::new();
    let mut line = String::new();

    loop {
        line.clear();

        buf_reader.read_line(&mut line)?;

        if line.is_empty() {
            return Err(HttpParseError::InvalidHeader); // Connection closed
        }

        // Empty line means end of headers
        if line == "\r\n" {
            break;
        }

        let header: HttpHeader = process_single_header_field(&line)?;

        if header.key.eq_ignore_ascii_case("content-length")
            && headers
                .iter()
                .any(|h| h.key.eq_ignore_ascii_case("content-length"))
        {
            return Err(HttpParseError::InvalidHeader);
        }

        headers.insert(header);
    }

    Ok(headers)
}

pub fn parse_request_body(
    buf_reader: &mut BufReader<&TcpStream>,
    body_size_header: &HttpHeader,
) -> Result<Option<ParsedRequestBody>, HttpParseError> {
    // Parses request body per RFC 7230 section 3.3
    if body_size_header.key.eq_ignore_ascii_case("Content-Length") {
        return process_content_length(buf_reader, body_size_header);
    } else if body_size_header
        .key
        .eq_ignore_ascii_case("Transfer-Encoding")
    {
        return process_transfer_encoding(buf_reader, body_size_header);
    }

    return Ok(None);
}

pub fn process_single_header_field(header: &str) -> Result<HttpHeader, HttpParseError> {
    let header = header.trim_end_matches(|c| c == '\r' || c == '\n');

    let (key, value) = header
        .split_once(':')
        .ok_or(HttpParseError::InvalidHeader)?;

    if key.is_empty() {
        return Err(HttpParseError::InvalidHeader);
    }

    let valid_token = key
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b));

    if !valid_token {
        return Err(HttpParseError::InvalidHeader);
    }

    if value.contains('\r') || value.contains('\n') {
        return Err(HttpParseError::InvalidHeader);
    }

    if value.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7F) {
        return Err(HttpParseError::InvalidHeader);
    }

    let value = value.trim_matches([' ', '\t']);

    Ok(HttpHeader {
        key: key.to_string(),
        value: value.to_string(),
    })
}

fn process_content_length(
    buf_reader: &mut BufReader<&TcpStream>,
    body_size_header: &HttpHeader,
) -> Result<Option<ParsedRequestBody>, HttpParseError> {
    // Reads body using Content-Length header
    let length: usize = body_size_header
        .value
        .parse()
        .map_err(|_| HttpParseError::InvalidRequestBody)?;

    if length == 0 {
        return Ok(Some(ParsedRequestBody {
            body: None,
            trailers: None,
        }));
    }

    let mut body = vec![0u8; length];

    buf_reader.read_exact(&mut body)?;

    return Ok(Some(ParsedRequestBody {
        body: Some(body),
        trailers: None,
    }));
}

fn process_transfer_encoding(
    buf_reader: &mut BufReader<&TcpStream>,
    body_size_header: &HttpHeader,
) -> Result<Option<ParsedRequestBody>, HttpParseError> {
    // Reads chunked transfer encoding per RFC 7230 section 4.1
    if !body_size_header.value.eq_ignore_ascii_case("chunked") {
        return Err(HttpParseError::InvalidRequestBody);
    }

    let mut body: Vec<u8> = Vec::new();

    loop {
        let mut line = String::new();

        buf_reader.read_line(&mut line)?;

        let chunk_size_line = line.trim();

        let (size, _extensions) = chunk_size_line
            .split_once(';')
            .unwrap_or((chunk_size_line, ""));

        let chunk_size =
            usize::from_str_radix(size, 16).map_err(|_| HttpParseError::InvalidRequestBody)?;

        if chunk_size == 0 {
            // read trailer field

            let trailers: Option<Vec<HttpHeader>> = process_trailer(buf_reader)?;

            return Ok(Some(ParsedRequestBody {
                body: Some(body),
                trailers,
            }));
        }

        let mut chunk_data = vec![0u8; chunk_size];
        buf_reader.read_exact(&mut chunk_data)?;

        body.extend_from_slice(&chunk_data);

        // Consume the CRLF after each chunk's data
        let mut crlf = [0u8; 2];

        buf_reader.read_exact(&mut crlf)?;

        if crlf != *b"\r\n" {
            return Err(HttpParseError::InvalidRequestBody);
        }
    }
}

fn process_trailer(
    buf_reader: &mut BufReader<&TcpStream>,
) -> Result<Option<Vec<HttpHeader>>, HttpParseError> {
    let mut trailer_line = String::new();
    let mut trailers: Vec<HttpHeader> = Vec::new();

    loop {
        trailer_line.clear();

        buf_reader.read_line(&mut trailer_line)?;

        // Unexpected end of stream
        if trailer_line.is_empty() {
            return Err(HttpParseError::InvalidRequestBody);
        }

        // End of trailer section
        if trailer_line == "\r\n" {
            break;
        }

        let trailer = process_single_header_field(&trailer_line)?;

        if ["content-length", "transfer-encoding", "host"]
            .iter()
            .any(|f| trailer.key.eq_ignore_ascii_case(f))
        {
            return Err(HttpParseError::InvalidRequestBody);
        }

        trailers.push(trailer);
    }

    if trailers.is_empty() {
        Ok(None)
    } else {
        Ok(Some(trailers))
    }
}

pub fn parse_uri_path(path: &str) -> Result<Vec<String>, HttpParseError> {
    // Parses URI path per RFC 3986 section 3.3
    is_valid_uri_path(path)?;

    Ok(path.split('/').skip(1).map(str::to_owned).collect())
}

pub fn is_valid_uri_path(path: &str) -> Result<(), HttpParseError> {
    if !path.starts_with('/') {
        return Err(HttpParseError::InvalidPath);
    }

    let bytes = path.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let byte = bytes[i];

        if byte == b'/' {
            i += 1;
            continue;
        }

        if byte == b'%' {
            if i + 2 >= bytes.len()
                || !bytes[i + 1].is_ascii_hexdigit()
                || !bytes[i + 2].is_ascii_hexdigit()
            {
                return Err(HttpParseError::InvalidPath);
            }

            i += 3;
            continue;
        }

        let is_pchar = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'.'
                    | b'_'
                    | b'~'
                    | b'!'
                    | b'$'
                    | b'&'
                    | b'\''
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b';'
                    | b'='
                    | b':'
                    | b'@'
            );

        if !is_pchar {
            return Err(HttpParseError::InvalidPath);
        }

        i += 1;
    }

    Ok(())
}

pub fn parse_query_parameters(query: &str) -> Result<Vec<QueryParameter>, HttpParseError> {
    // Parses query string per RFC 3986 section 3.4
    is_valid_uri_query(query)?;

    let mut result: Vec<QueryParameter> = Vec::new();

    for parameter in query.split('&') {
        match parameter.split_once('=') {
            Some((key, value)) => {
                is_valid_parameter(key, value)?;

                result.push(QueryParameter::new(key.to_string(), value.to_string()));
            }
            None => {
                return Err(HttpParseError::InvalidQueryParameter);
            }
        }
    }

    Ok(result)
}

pub fn is_valid_uri_query(query: &str) -> Result<(), HttpParseError> {
    let bytes = query.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let byte = bytes[i];

        if byte == b'%' {
            if i + 2 >= bytes.len()
                || !bytes[i + 1].is_ascii_hexdigit()
                || !bytes[i + 2].is_ascii_hexdigit()
            {
                return Err(HttpParseError::InvalidQuery);
            }

            i += 3;
            continue;
        }

        let is_pchar = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'.'
                    | b'_'
                    | b'~'
                    | b'!'
                    | b'$'
                    | b'&'
                    | b'\''
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b';'
                    | b'='
                    | b':'
                    | b'@'
            );

        let is_query_character = is_pchar || byte == b'/' || byte == b'?';

        if !is_query_character {
            return Err(HttpParseError::InvalidQuery);
        }

        i += 1;
    }

    Ok(())
}

pub fn is_valid_parameter(key: &str, value: &str) -> Result<(), HttpParseError> {
    if key.is_empty() {
        return Err(HttpParseError::InvalidQueryParameter);
    }

    if value.is_empty() {
        return Err(HttpParseError::InvalidQueryParameter);
    }

    Ok(())
}
