"""Documentation source for the docs site.

Embedded here so PROJECT_DOCUMENTATION.md stays a local-only file and is
never committed to the repository.
"""

DOCS_MD = r"""# Relay Web Server — Project Documentation

## 1. Overview

Relay Web Server is a small, educational HTTP/1.1 server written in Rust. It uses the Rust standard library for TCP networking and thread management rather than a web framework.

The project demonstrates the complete server request lifecycle:

1. Start a TCP listener on an IPv4 host and port.
2. Accept client connections.
3. Dispatch each connection to a worker in a custom thread pool.
4. Parse the raw HTTP request line, headers, query parameters, and optional body.
5. Route the request to a handler.
6. Build and write an HTTP/1.1 response over the TCP stream.

The implementation is intended primarily for learning networking, HTTP parsing, static file delivery, and Rust concurrency. It is not a drop-in replacement for a production web server.

## 2. Technology Stack

| Area | Technology |
|---|---|
| Language | Rust 2024 edition |
| Networking | `std::net::TcpListener` and `std::net::TcpStream` |
| Concurrency | Custom `ThreadPool`, `Arc`, `Mutex`, and `mpsc` channel |
| Configuration | JSON loaded with `serde_json` |
| Static file access | Standard filesystem APIs |
| Error handling | `anyhow`, `thiserror`, and Rust `Result` types |
| Testing | Rust integration tests and `tempfile` |

Dependencies are declared in `Cargo.toml`.

- `serde_json` loads and parses configuration JSON.
- `lazy_static` is declared but is no longer imported by application modules.
- `thiserror` provides typed error support, while `anyhow` supports contextual application errors.
- `rand` generates random boundaries for multipart range bodies.
- `tempfile` creates temporary directories and files in tests.

## 3. Repository Layout

```text
Relay-Web-Server/
├── src/
│   ├── main.rs                         # Program entry point
│   ├── lib.rs                          # Public module exports
│   ├── builders/
│   │   ├── tcp_listener_builder.rs     # TCP listener construction
│   │   └── thread_pool_builder.rs     # Worker thread pool
│   ├── configs/
│   │   ├── configuration_manager.rs    # JSON configuration loader
│   │   └── DefaultConfigsFile.json     # Default server settings
│   ├── handlers/
│   │   ├── connection_handler.rs       # Request routing
│   │   ├── echo_handler.rs             # Echoes request headers/body
│   │   ├── root_head_handler.rs        # HEAD / handling
│   │   └── static_files_handler.rs     # Static file responses
│   ├── http/
│   │   ├── request_parser.rs           # HTTP request parsing
│   │   ├── response_builder.rs         # HTTP status/header/body assembly
│   │   ├── response_writer.rs          # Writes encoded bytes to a stream
│   │   ├── range.rs                    # Byte range parsing and response helpers
│   │   ├── content_type.rs             # Extension-to-MIME-type mapping
│   │   ├── models/                     # Request, response, header, and range types
│   │   └── enums/                      # Methods, statuses, and parse errors
│   └── webroot/
│       ├── webroothandler.rs           # Safe filesystem lookup
│       └── static_files/
│           ├── main.html               # Main page
│           └── 404.html                # Missing-file page
├── tests/
│   ├── handlers_tests/                 # Handler and routing tests
│   ├── http_parser_tests/              # Request parsing tests
│   ├── misc_tests/                     # Config, listener, thread pool, webroot tests
│   └── response_builder_tests/         # Response construction tests
├── assets/relay-web-server.png
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## 4. Startup and Runtime Flow

`src/main.rs` is the executable entry point.

1. A static `LazyLock<ConfigurationManager>` loads `src/configs/DefaultConfigsFile.json`.
2. `TcpListenerBuilder::build` validates and binds the configured IPv4 host and port.
3. `ThreadPool::new` creates the configured number of worker threads.
4. The process enters `TcpListener::incoming()` and accepts connections.
5. TCP Nagle buffering is disabled with `TcpStream::set_nodelay(true)`.
6. Each stream is sent as a job to the thread pool.
7. `handle_connection` parses and routes the request.

The worker pool uses one bounded `mpsc` channel shared through `Arc<Mutex<Receiver<Job>>>`. Jobs are boxed `FnOnce` closures that are `Send + 'static`. On shutdown, dropping the pool closes the sender and joins every worker.

## 5. Configuration

The default configuration is:

```json
{
  "host": "127.0.0.1",
  "port": "9999",
  "threads_number": 5
}
```

Supported keys are exactly:

| Key | Type | Behavior |
|---|---|---|
| `host` | String | IPv4 address only |
| `port` | String or JSON number | Bound to a TCP port; `0` means the OS chooses a port |
| `threads_number` | Positive JSON integer | Number of worker threads |

`ConfigurationManager` removes unknown keys and applies defaults for missing keys:

- Host: `127.0.0.1`
- Port: `0`
- Threads: available CPU parallelism, or 5 if that value cannot be determined

The listener validates the host as an IPv4 address and restricts configured ports to `1024–65535`, while also accepting port `0`.

To change settings, edit `src/configs/DefaultConfigsFile.json` or construct `ConfigurationManager` with another JSON path in code.

## 6. HTTP Request Processing

`parse_request` reads from a `BufReader<&TcpStream>` and produces `HttpRequest`.

### 6.1 Supported Request Methods

The parser recognizes:

- `GET`
- `POST`
- `PUT`
- `DELETE`
- `HEAD`
- `PATCH`

Unknown methods return `HttpParseError::InvalidRequestMethod`.

### 6.2 Request Line

The parser accepts a three-part request line:

```text
METHOD request-target HTTP/version
```

The HTTP version must use a numeric `HTTP/<major>.<minor>` shape. Extra whitespace-separated fields make the request line invalid.

### 6.3 Paths and Query Parameters

The request target is split into path and query components at the first `?`.

Paths must:

- Begin with `/`.
- Use valid URI path characters.
- Use valid `%HH` percent-encoding.

Query strings use `key=value` pairs separated by `&`. Both keys and values must be non-empty.

### 6.4 Headers

Headers are parsed into a `HashSet<HttpHeader>`. Header names must use HTTP token characters. Header values may contain tabs but not control characters or newlines. Duplicate `Content-Length` fields are rejected.

If both `Content-Length` and `Transfer-Encoding` are present, the parser returns `ConflictingBodyHeaders`.

### 6.5 Request Bodies

The parser supports:

- Fixed-length bodies using `Content-Length`.
- Chunked bodies using `Transfer-Encoding: chunked`.
- Chunk extensions in chunk-size lines.
- Trailers at the end of a chunked body.

Trailer fields cannot redefine `Content-Length`, `Transfer-Encoding`, or `Host`.

## 7. Routing and Supported Endpoints

Routing is implemented in `src/handlers/connection_handler.rs`.

| Path | Method | Behavior |
|---|---|---|
| `/` | `HEAD` | Returns a `200 OK` response with no body |
| `/` | `GET` | Returns `src/webroot/static_files/main.html` |
| `/echo` | `GET` | Echoes the request headers and body |
| `/staticfile/<name>` | `GET` or `HEAD` | Returns the matching file under `src/webroot/static_files/` |
| `/staticfile/` | `GET` or `HEAD` | Returns `main.html` |
| Unknown path | `GET` or `HEAD` | Returns `404.html` with status `404 Not Found` |

For static-file paths, routing maps:

```text
/staticfile/main.html -> src/webroot/static_files/main.html
/staticfile/404.html  -> src/webroot/static_files/404.html
```

Other methods on static-file routes currently become `400 Bad Request`.

## 8. Static File Serving

`webroot/webroothandler.rs` resolves files beneath `src/webroot`.

Security and resolution behavior:

- Rejects empty paths.
- Converts relative-looking request paths to paths relative to the web root.
- Rejects parent-directory components, root components, and Windows path prefixes.
- Canonicalizes the web root and requested file.
- Rejects files outside the canonical web root.
- Reads the canonical file and returns its bytes.

Static responses include:

- `Content-Type`, based on file extension.
- `Content-Length`.
- `Accept-Ranges: bytes`.
- `source: relay_web_server`.
- `Creator: mohammad`.

Supported MIME mappings include HTML, CSS, JavaScript, JSON, PNG, JPEG, GIF, SVG, ICO, and text; unknown extensions fall back to `application/octet-stream`.

## 9. Echo Endpoint

`/echo` returns `200 OK` and preserves the request headers, with two exceptions:

- `Transfer-Encoding` is removed.
- `Content-Length` is removed and recreated from the echo body size.

The request body, if present, becomes the response body. Echo responses include the common Relay headers.

## 10. Response Construction

`HttpResponse` contains:

- A status enum.
- A `HashSet<HttpHeader>`.
- An optional response body.

`ResponseBuilder` builds:

```text
HTTP/1.1 <status-code> <status-text>\r\n
<header-name>: <header-value>\r\n
...
\r\n
<body bytes>
```

Response header names are validated for token syntax and colon placement. Header values reject CR, LF, forbidden control characters, and DEL.

Status support includes:

| Status | Code |
|---|---:|
| OK | 200 |
| Created | 201 |
| Bad Request | 400 |
| Not Found | 404 |
| Internal Server Error | 500 |
| Partial Content | 206 |
| Range Not Satisfiable | 416 |

The response builder only permits bodies for selected statuses, primarily success and error responses.

## 11. Range Request Support

The project includes a range-processing module at `src/http/range.rs`. It can:

- Parse `Range: bytes=start-end`.
- Parse open-ended ranges such as `bytes=start-`.
- Parse suffix ranges such as `bytes=-500`.
- Parse comma-separated ranges.
- Build single-range `206` responses.
- Build multipart `multipart/byteranges` responses.
- Build `416` responses with `Content-Range: bytes */<size>`.

**Implementation caveat:** range handling is not currently connected to `handle_get_request` in `static_files_handler.rs`. The integration call is absent, and `handle_get_request` is currently empty. Therefore, range behavior in `src/http/range.rs` exists and is unit-tested in the codebase, but ordinary static-file HTTP requests do not currently use it.

## 12. Core Types

| Type | Purpose |
|---|---|
| `HttpRequest` | Parsed method, path, query parameters, version, headers, and body |
| `ParsedPath` | Raw path, path segments, and trailing-slash state |
| `ParsedRequestBody` | Optional body bytes and optional trailers |
| `QueryParameter` | Query key/value pair |
| `HttpResponse` | Status, headers, and optional body |
| `HttpHeader` | Header key and value |
| `HttpError` | HTTP error status and contextual message |
| `ByteRange` | Optional start and optional end of a range |
| `ExtractedRange` | Resolved start/end and extracted bytes |

## 13. Error Handling

HTTP parse errors include:

- Invalid request line
- Invalid request method
- Invalid HTTP version
- Invalid path or query
- Invalid header
- Invalid body
- Conflicting `Content-Length` and `Transfer-Encoding`
- Invalid trailer field

The connection handler currently unwraps `parse_request(...)`. Parsing or stream errors can therefore panic the worker job rather than emitting a structured HTTP `400` response.

File lookup failures are converted into the configured `404.html` response when serving static files. Listener binding and configuration loading failures use startup panics in `main`.

## 14. Test Suite

The test suite mirrors the source modules:

- `handlers_tests`: connection routing, echo, root HEAD, and static-file handlers
- `http_parser_tests`: request lines, headers, bodies, chunking, paths, query strings, and parse errors
- `misc_tests`: configuration, listener construction, thread pool, and webroot path safety
- `response_builder_tests`: status lines, headers, bodies, and response writing

Run tests with:

```bash
cargo test
```

The suite could not be completed in the current Windows environment because `dlltool.exe` under `C:\MinGW\bin` could not create valid import libraries for `bcryptprimitives.dll`, `kernel32.dll`, and `getrandom` dependencies. This is a local toolchain/linker issue, not a reported Rust test failure.

## 15. Build and Run

### Prerequisites

- Rust and Cargo supporting edition 2024
- A Windows-compatible Rust linker/toolchain, or another supported Rust host toolchain

### Run

```bash
cargo run
```

The default server listens on:

```text
127.0.0.1:9999
```

Example requests:

```bash
# Main page
curl http://127.0.0.1:9999/

# Root HEAD request
curl -I http://127.0.0.1:9999/

# Echo endpoint
curl -X GET -H "X-Test: relay" --data "hello" http://127.0.0.1:9999/echo

# Static file
curl http://127.0.0.1:9999/staticfile/main.html

# Missing static file
curl -i http://127.0.0.1:9999/staticfile/does-not-exist.html
```

Build artifacts are produced under `target/`.

## 16. Security and Production Considerations

The server includes basic static-path traversal protection, but it is not production-hardened.

Relevant gaps include:

- No TLS or HTTPS support.
- No authentication or authorization.
- No general malformed-request HTTP error response.
- No persistent data store or dynamic application API.
- No virtual-host, reverse-proxy, compression, or caching subsystem.
- No graceful shutdown signal handling.
- Limited HTTP method routing.
- Echo response behavior can expose caller-supplied headers and body.
- Range support is implemented below the static-file handler but not integrated.
- Worker-thread queue send failures would unwrap and panic.
- `incoming()` stream errors are unwrapped rather than logged and skipped.
- No request-size or timeout limits are configured.
- No cache headers or conditional request support.
- No keep-alive connection pool or persistent-connections implementation.

## 17. Known Documentation and Repository Notes

- The README claims range request support, but range handling is not connected to the static-file GET path in the current source.
- A `LICENSE` file exists and declares MIT licensing.
- `.github/workflows/docs.yml` regenerates the `docs/` site on pushes; no build or test CI exists yet.
- The root image asset is a README screenshot and is not a runtime asset.
- The `target/` directory contains local build products and should not be documented as source code.
- `lazy_static` appears in dependencies but no application source currently uses it.

## 18. Development Guidance

The cleanest extension points are:

- Add parsed `Range` handling to `StaticFilesHandler::handle_get_request`.
- Replace `unwrap()` calls in connection and startup flows with explicit HTTP/stream error handling.
- Add a centralized route table or handler trait.
- Add `Connection: close` behavior or HTTP keep-alive support.
- Enforce request size and idle-time limits.
- Add integration tests for malformed connections and range responses.
- Add a build-and-test CI workflow for the supported toolchains.
"""
