use std::collections::HashSet;
use std::net::TcpStream;

use crate::http::enums::status_code::HttpStatus;
use crate::http::models::http_header::HttpHeader;
use crate::http::models::http_response::HttpResponse;
use crate::http::respone_writer::write_respone;
use crate::webroot::webroothandler::serve_file;

const INDEX_URI: &str = "static_files/main.html";
const NOT_FOUND_URI: &str = "static_files/404.html";

pub fn handel_static_file_request(path: &str, stream: &TcpStream) {
    let file_uri = match path.strip_prefix("/staticfile") {
        Some("") | Some("/") => INDEX_URI.to_string(),
        Some(rest) => format!("static_files/{}", rest.trim_start_matches('/')),
        None => String::new(),
    };

    let (status, uri, body) = match serve_file(&file_uri) {
        Ok(body) => (HttpStatus::Ok, file_uri, body),
        Err(_) => {
            let body = serve_file(NOT_FOUND_URI).unwrap_or_default();
            (HttpStatus::NotFound, NOT_FOUND_URI.to_string(), body)
        }
    };

    let mut headers: HashSet<HttpHeader> = HashSet::new();

    headers.insert(HttpHeader {
        key: "Content-Type".to_string(),
        value: content_type_for(&uri).to_string(),
    });
    headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: body.len().to_string(),
    });
    headers.insert(HttpHeader {
        key: "source".to_string(),
        value: "relay_web_server".to_string(),
    });

    let mut response = HttpResponse::new();
    response.status = status;
    response.headers = headers;
    response.body = Some(body);

    if let Err(error) = write_respone(stream, response) {
        eprintln!("Failed to write static file response: {error}");
    }
}

fn content_type_for(uri: &str) -> &'static str {
    let extension = uri.rsplit('.').next().unwrap_or_default();

    match extension {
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
