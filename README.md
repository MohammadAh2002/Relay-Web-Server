![Relay Web Server](assets/relay-web-server.png)

# Relay – Rust Web Server

I have always been interested in understanding how things work internally, rather than simply using existing tools and technologies. I wanted to take that curiosity further by building something from scratch, so I decided to build a web server to explore how web servers actually work and strengthen my knowledge of networking and HTTP.

My goal was not just to build a working web server, but to understand the engineering decisions and mechanisms behind it, while creating something that resembles a real-world software project.

Instead of relying on existing web frameworks, I implemented the core functionality myself, starting with TCP connections, HTTP request parsing, and response construction, and gradually expanding the server's capabilities.

I developed the implementation independently, without using AI to generate or write the code. I used AI only as a supporting tool to explore potential edge cases, identify testing scenarios, and better understand requirements while studying HTTP RFC specifications.

## 📖 RFCs and Implementation Approach

I used the official HTTP RFC specifications as a primary reference throughout the development process. They helped me understand how HTTP works, identify the features and requirements to implement, and learn the rules governing different parts of the protocol.

I made an effort to follow the specifications as closely as possible, understanding the reasoning behind different behaviors and how they should be handled in practice.

However, not every implementation decision was necessarily dictated by an RFC. In some cases, I made my own design decisions, simplified certain behaviors, or chose a particular approach based on the project's scope and what I wanted to learn.

The goal was to understand the specifications, apply them in practice, and make informed engineering decisions rather than blindly follow documentation.

## ⚙️ Features and Implementation

The codebase is organized into focused modules, each responsible for a specific part of the server. Together they form the full request lifecycle: a TCP connection is accepted, an HTTP request is parsed, a handler produces a response, and the response is written back to the client.

- **`src/builders/` — Server Construction:** builds the infrastructure the server runs on — `TcpListenerBuilder` creates and configures the TCP listener, and `ThreadPoolBuilder` creates the custom thread pool used to handle connections concurrently.
- **`src/configs/` — Configuration Management:** `ConfigurationManager` loads and manages server settings from configuration files, providing a single source of truth consumed by the builders and handlers.
- **`src/handlers/` — Connection & Request Handling:** `ConnectionHandler` orchestrates a single client connection — reading the request, routing it, and writing the response back over the TCP stream — while `EchoHandler` and `StaticFilesHandler` produce responses.
- **`src/http/` — HTTP Protocol Layer:** `RequestParser` parses raw bytes into structured HTTP requests (request line, headers, query parameters, body), `ResponseBuilder` constructs responses, `ResponseWriter` writes them back to the client, and the cache module generates validators and evaluates conditional requests. Models and enums define the core types (`HttpRequest`, `HttpResponse`, `HttpHeader`, `StatusCode`, `Method`) and error types for malformed input. This is where RFC 9110 and RFC 9112 are applied directly.
- **`src/webroot/` — Static File Serving:** `WebrootHandler` safely resolves request paths to files on disk, with validation to prevent path traversal outside the web root.
- **`src/main.rs` / `src/lib.rs` — Entry Points:** `main.rs` wires everything together — loads configuration, builds the listener and thread pool, and starts accepting connections — while `lib.rs` exposes the modules so they can be tested independently.
- **`tests/` — Test Suite:** tests mirror the module structure, covering each component in isolation — parsing, response building, handlers, builders, configuration, webroot resolution, and cache validation.

## 🌐 How to Use the Server

Before running the server, make sure you have **Rust** installed on your machine.

From the root of the project, run:

```bash
cargo run
```

After the server starts, it will show the **port** and available **request paths** you can use.

The server handles HTTP requests through the following routes:

- **`/` — Main Page:** returns the server's main HTML page.
- **`/echo` — Echo Request:** returns the same request received by the server.
- **`/staticfile/<filename.ext>` — Static Files:** returns a file from the static files directory. Static file requests must start with `/staticfile/`, followed by the filename (for example, `/staticfile/main.html`).
- **Range Requests:** The server supports HTTP Range Requests for static files (RFC 9110, Section 14). Clients can request specific byte ranges using the `Range` header. For example:
  - Single range: `Range: bytes=0-1023`
  - Multiple ranges: `Range: bytes=0-499,1000-1499`

  The server responds with `206 Partial Content` for valid ranges, `416 Range Not Satisfiable` for invalid ranges, and includes an `Accept-Ranges: bytes` header to advertise support.
- **HTTP Caching:** The server supports conditional requests for static files. Successful `GET` responses include `ETag` and `Last-Modified` validators. Clients can revalidate cached files using:
  - ETag validation: `If-None-Match: "<etag>"`
  - Date validation: `If-Modified-Since: <http-date>`

  The server responds with `304 Not Modified` without a body when the file has not changed.
- **Missing Static File:** if the requested file does not exist, the server returns the error page.

## 📚 Learning Resources

The project was developed with reference to the following documentation, Courses and specifications:

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust Standard Library](https://doc.rust-lang.org/std/)
- [RFC 9110 – HTTP Semantics](https://www.rfc-editor.org/rfc/rfc9110)
- [RFC 9112 – HTTP/1.1](https://www.rfc-editor.org/rfc/rfc9112)
- [Build Your Own Web Server In Node.JS | Build Your Own Web Server From Scratch In Node.JS](https://build-your-own.org/webserver/)
- [Create a Simple HTTP Server in Java Tutorial Series](https://youtube.com/playlist?list=PLAuGQNR28pW56GigraPdiI0oKwcs8gglW&si=qV4wKOqIil1r78KU)

It was a great experience writing code by hand, no AI — understanding how things are built, how they work, and more.

## License

This project is licensed under the MIT License.
See the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 Mohammad Ahmad.