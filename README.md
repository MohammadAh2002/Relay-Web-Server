# Relay – Rust Web Server

**Built from the wire up.**

Relay is a web server built from the ground up using Rust, focusing on understanding and implementing the fundamentals of network programming and HTTP communication.

**A project built through hands-on implementation and independent learning.**

I developed Relay myself, writing the implementation from scratch to understand how web servers and the underlying technologies actually work. I did not use AI to generate or write the implementation. I used AI only as a supporting tool to explore potential edge cases, identify testing scenarios, and better understand requirements when studying HTTP RFC specifications.

My goal was not simply to build a working web server, but to understand the engineering decisions and mechanisms behind it.

Rather than relying on existing web frameworks, this project explores how a web server works internally, from accepting TCP connections and parsing HTTP requests to constructing HTTP responses.

The project emphasizes low-level networking, protocol correctness, concurrency, error handling, and modular software architecture.

## 🎯 Objectives

This project was developed to explore how web servers work internally and gain practical experience with Rust and network programming.

It aims to:

- 🌐 Understand TCP networking and socket communication using Rust.
- 🔄 Implement HTTP/1.1 request parsing and response construction.
- 🧱 Build a modular web server without relying on a full web framework.
- ⚙️ Implement concurrent request handling using a custom thread pool.
- 📂 Serve static files from a configurable web root.
- 🛡️ Handle malformed requests, invalid input, and filesystem path traversal.
- 🧠 Explore HTTP protocol specifications and implement standards-compliant behavior.
- 🧪 Write tests for networking, HTTP parsing, and server components.

## 🏗️ Architecture Overview

Relay is organized into two main layers: the **Networking Layer**, which handles connections, concurrency, and server configuration, and the **HTTP Layer**, which handles request parsing and response construction.

### 1. 🌐 Networking Layer (Main Layer)

The core layer of the server — responsible for establishing and managing TCP connections and configuring the server through a centralized configuration manager.

Features include:

- **TcpListenerBuilder:** Configures and creates the TCP listener.
- **Thread Pool:** Distributes connection-handling tasks across worker threads.
- **Configuration Manager:** Centralized configuration loaded from JSON configuration files.

### 2. 📡 HTTP Layer

Responsible for processing HTTP communication.

Components include:

- **HTTP Request Parser:** Parses incoming HTTP requests.
- **HTTP Response Builder:** Constructs HTTP responses, including status lines, headers, and response bodies.

## 🧱 Design Principles

The project emphasizes:

- **Separation of Concerns:** Networking, parsing, configuration, and response construction are separated.
- **Error Propagation:** Errors are handled explicitly across component boundaries.
- **Concurrency:** Multiple connections are handled through a custom thread pool.
- **Protocol Correctness:** HTTP behavior is developed with reference to the relevant RFC specifications.
- **Testability:** Components are designed to be tested independently.

## 📚 Learning Resources

The implementation is guided by documentation and protocol specifications, including:

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust Standard Library](https://doc.rust-lang.org/std/)
- [RFC 9110 – HTTP Semantics](https://www.rfc-editor.org/rfc/rfc9110)
- [RFC 9112 – HTTP/1.1](https://www.rfc-editor.org/rfc/rfc9112)