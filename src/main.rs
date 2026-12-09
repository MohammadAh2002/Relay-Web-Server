use std::sync::LazyLock;
use std::{error::Error, net::TcpListener};

mod builders;
use builders::tcp_listener_builder;
use builders::thread_pool_builder;

mod handlers;
use handlers::connection_handler;

mod http;

mod webroot;

mod configs;
use configs::configuration_manager;

use crate::{
    configuration_manager::ConfigurationManager,
};

fn main() {
    println!("Starting Server...");

    static SERVER_CONFIGS: LazyLock<ConfigurationManager> = LazyLock::new(|| {
        ConfigurationManager::new(Some("src/configs/DefaultConfigsFile.json"))
            .unwrap_or_else(|error| panic!("Failed to load configuration: {error}"))
    });

    let listener: Result<TcpListener, Box<dyn Error>> =
        tcp_listener_builder::TcpListenerBuilder::build(
            &SERVER_CONFIGS
                .get_value("host")
                .and_then(|value| value.as_str())
                .unwrap(),
            &SERVER_CONFIGS
                .get_value("port")
                .and_then(|value| value.as_str())
                .unwrap(),
        );

    let pool = thread_pool_builder::ThreadPool::new(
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
            connection_handler::handle_connection(stream);
        });
    }
}
