use std::sync::LazyLock;
use std::{error::Error, net::TcpListener};

use relay_web_server::{TcpListenerBuilder, ThreadPool, handle_connection, ConfigurationManager};

fn main() {
    println!("Starting Server...");

    static SERVER_CONFIGS: LazyLock<ConfigurationManager> = LazyLock::new(|| {
        ConfigurationManager::new(Some("src/configs/DefaultConfigsFile.json"))
            .unwrap_or_else(|error| panic!("Failed to load configuration: {error}"))
    });

    let listener: Result<TcpListener, Box<dyn Error>> =
        TcpListenerBuilder::build(
            &SERVER_CONFIGS
                .get_value("host")
                .and_then(|value| value.as_str())
                .unwrap(),
            &SERVER_CONFIGS
                .get_value("port")
                .and_then(|value| value.as_str())
                .unwrap(),
        );

    let pool = ThreadPool::new(
        SERVER_CONFIGS
            .get_value("threads_number")
            .and_then(|value| value.as_u64())
            .map(|value| value as usize)
            .unwrap(),
    );

    println!("Waiting for requests...\n\n");

    for stream in listener.unwrap().incoming() {
        let stream = stream.unwrap();

        // Disable Nagle’s algorithm
        stream.set_nodelay(true).unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }
}
