use crate::http::models::http_response::HttpResponse;
use crate::http::enums::status_code::HttpStatus;
use crate::http::models::http_header::HttpHeader;
use crate::http::models::http_error::HttpError;

use anyhow::{Context, Result};
use std::{
    net::TcpStream,
    io::Write
};
use std::collections::HashSet;

pub fn write_respone(mut stream: &TcpStream, response: HttpResponse) -> Result<()>{

    let response: Result<Vec<u8>, HttpError> = build_respone(response);

     match response {
        Ok(result) => {
            stream.write_all(&result)
                .context("Failed to write HTTP response to TCP stream")?;
        }
        Err(error) => {
            return Err(anyhow::anyhow!("{}", error));
        }
    }
    
    Ok(())
}

pub fn build_respone(response: HttpResponse) -> Result<Vec<u8>, HttpError>{

   let status_line = build_status_line(&response.status)
        .map_err(|e| e.context("Failed to build status line"))?;

    let headers = build_headers(&response.headers)
        .map_err(|e| e.context("Failed to build headers"))?;

    let body = build_body(&response)
        .transpose()
        .map_err(|e| e.context("Failed to build response body"))?;

    let mut output = Vec::new();
    
    output.extend_from_slice(status_line.as_bytes());
    output.extend_from_slice(b"\r\n");

    for header in &headers {
        output.extend_from_slice(header.as_bytes());
        output.extend_from_slice(b"\r\n");
    }

    output.extend_from_slice(b"\r\n");

    if let Some(bytes) = body {
        output.extend_from_slice(bytes);
    }

    Ok(output)
}

pub fn build_status_line(status: &HttpStatus) -> Result<String, HttpError> {

    if *status == HttpStatus::Default || status.code() == 0 {
        return Err(HttpError::new(
                HttpStatus::InternalServerError,
                "somthing went wrong in building the respone",
            ));
    }

    Ok(format!("HTTP/1.1 {} {}", status.code(), status.text()))
}

pub fn build_headers(headers: &HashSet<HttpHeader>)-> Result<Vec<String>, HttpError>{

    let mut headers_list: Vec<String> = Vec::new();

    for header in headers{

        if header.key.contains(':') {
            return Err(HttpError::new(
                HttpStatus::InternalServerError,
                "Header name cannot contain ':'",
            ));
        }

        headers_list.push(format!("{}: {}", header.key, header.value));

    }

    for header in &headers_list {

        validate_header(header)
            .map_err(|e| e.context("Failed to validate generated HTTP headers"))?;

    }

    Ok(headers_list)

}
pub fn validate_header(header: &str) -> Result<(), HttpError> {

    let (key, value) = header
        .split_once(':')
        .ok_or_else(|| {
            HttpError::new(
                HttpStatus::InternalServerError,
                "Header is missing a colon",
            )
        })?;

    if key.is_empty() {
        return Err(HttpError::new(
            HttpStatus::InternalServerError,
            "Header name cannot be empty",
        ));
    }

    let valid_token = key.bytes().all(|b| {
        b.is_ascii_alphanumeric()
            || b"!#$%&'*+-.^_`|~".contains(&b)
    });

    if !valid_token {
        return Err(HttpError::new(
            HttpStatus::InternalServerError,
            "Header name contains invalid characters",
        ));
    }

    if value.contains('\r') || value.contains('\n') {
        return Err(HttpError::new(
            HttpStatus::InternalServerError,
            "Header value contains CR or LF",
        ));
    }

    if value.bytes().any(|b| {
        (b < 0x20 && b != b'\t') || b == 0x7F
    }) {
        return Err(HttpError::new(
            HttpStatus::InternalServerError,
            "Header value contains forbidden control characters",
        ));
    }

    Ok(())
}

pub fn build_body(response: &HttpResponse) -> Option<Result<&[u8], HttpError>>{

    let body_allowed_list: Vec<HttpStatus> = vec![HttpStatus::Ok, HttpStatus::Created, HttpStatus::BadRequest, HttpStatus::NotFound, HttpStatus::InternalServerError];

    if body_allowed_list.contains(&response.status){
        Some(Ok(response.body.as_deref()?))
    }
    else{
        None
    }
}
