use crate::http::enums::HttpStatus;
use crate::http::models::{CachedEtag, HttpHeader, HttpRequest, HttpResponse};
use crate::webroot::webroothandler::resolve_file_path;
use sha2::{Digest, Sha256};

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, RwLock};
use std::time::SystemTime;

static ETAG_CACHE: LazyLock<RwLock<HashMap<PathBuf, CachedEtag>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

pub fn handle_cache_request(
    response: &mut HttpResponse,
    request: &HttpRequest,
    uri: &str,
    body: &[u8],
) -> bool {
    let path = match resolve_file_path(uri) {
        Ok(path) => path,
        Err(_) => {
            build_cache_error_response(response);
            return true;
        }
    };

    let (modified_time, file_size) = match std::fs::metadata(&path).and_then(|metadata| {
        metadata
            .modified()
            .map(|modified| (modified, metadata.len()))
    }) {
        Ok(values) => values,
        Err(_) => {
            build_cache_error_response(response);
            return true;
        }
    };

    let etag = get_or_create_etag(&path, modified_time, file_size, body);
    let last_modified = httpdate::fmt_http_date(modified_time);

    response.headers.insert(HttpHeader {
        key: "ETag".to_string(),
        value: etag.clone(),
    });

    response.headers.insert(HttpHeader {
        key: "Last-Modified".to_string(),
        value: last_modified.clone(),
    });

    // Look for If-None-Match.
    if let Some(header) = request
        .headers
        .iter()
        .find(|header| header.key.eq_ignore_ascii_case("if-none-match"))
    {
        if header.value.trim() == "*" || if_none_match_matches(&header.value, &etag) {
            response.status = HttpStatus::NotModified;
            return true;
        }

        return false;
    }

    // Look for If-Modified-Since.
    if let Some(header) = request
        .headers
        .iter()
        .find(|header| header.key.eq_ignore_ascii_case("if-modified-since"))
    {
        let client_date = httpdate::parse_http_date(&header.value);

        if let Ok(client_date) = client_date {
            let resource_date = httpdate::parse_http_date(&last_modified);

            if let Ok(resource_date) = resource_date {
                if resource_date <= client_date {
                    response.status = HttpStatus::NotModified;
                    return true;
                }
            }
        }
    }

    false
}

fn build_cache_error_response(response: &mut HttpResponse) {
    response.status = HttpStatus::InternalServerError;

    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: "0".to_string(),
    });

    response.body = None;
}

pub fn if_none_match_matches(header_value: &str, current_etag: &str) -> bool {
    let mut inside_quotes = false;
    let mut start = 0;

    for (index, character) in header_value.char_indices() {
        if character == '"' {
            inside_quotes = !inside_quotes;
        }

        if character == ',' && !inside_quotes {
            let etag = header_value[start..index].trim();

            if etag == current_etag {
                return true;
            }

            start = index + 1;
        }
    }

    let etag = header_value[start..].trim();

    etag == current_etag
}
fn generate_etag(body: &[u8]) -> String {
    let hash = Sha256::digest(body);

    format!("\"{:x}\"", hash)
}
fn get_or_create_etag(
    path: &Path,
    modified_time: SystemTime,
    file_size: u64,
    body: &[u8],
) -> String {
    {
        let cache = ETAG_CACHE.read().unwrap_or_else(|e| e.into_inner());

        if let Some(cached) = cache.get(path) {
            if cached.modified_time == modified_time && cached.file_size == file_size {
                return cached.etag.clone();
            }
        }
    }

    let etag = generate_etag(body);

    let cached_etag = CachedEtag {
        etag: etag.clone(),
        modified_time,
        file_size,
    };

    let mut cache = ETAG_CACHE.write().unwrap_or_else(|e| e.into_inner());
    cache.insert(path.to_path_buf(), cached_etag);

    etag
}
