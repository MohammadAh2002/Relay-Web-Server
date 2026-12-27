use crate::http::models::{HttpHeader, HttpResponse};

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
