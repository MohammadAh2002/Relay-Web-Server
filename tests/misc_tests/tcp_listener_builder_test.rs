use relay_web_server::builders::tcp_listener_builder::TcpListenerBuilder;
use std::net::TcpListener;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successfully_build_tcp_listener() {
        let result = TcpListenerBuilder::build("127.0.0.1", "0");

        assert!(result.is_ok());
    }

    #[test]
    fn test_ephemeral_port_is_assigned() {
        let listener = TcpListenerBuilder::build("127.0.0.1", "0").unwrap();

        assert_ne!(listener.local_addr().unwrap().port(), 0);
    }

    #[test]
    fn test_invalid_hosts() {
        // random host name
        assert!(
            TcpListenerBuilder::build("abc", "0").is_err(),
            "Invalid host"
        );
        // IPV6
        assert!(
            TcpListenerBuilder::build("::1", "0").is_err(),
            "Invalid host"
        );
        // out of range
        assert!(
            TcpListenerBuilder::build("999.999.999.999", "0").is_err(),
            "Invalid host"
        );
    }

    #[test]
    fn test_invalid_port() {
        for port in ["5", "1023", "65536", "abc"] {
            assert!(
                TcpListenerBuilder::build("127.0.0.1", port).is_err(),
                "expected error for port {port}"
            );
        }
    }

    #[test]
    fn test_random_port() {
        let result1 = TcpListenerBuilder::build("127.0.0.1", "0");
        let result2 = TcpListenerBuilder::build("127.0.0.1", "0");

        assert_ne!(
            result1.unwrap().local_addr().unwrap(),
            result2.unwrap().local_addr().unwrap()
        );
    }

    #[test]
    fn test_occupied_port_should_return_error() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();

        if port < 1024 {
            return;
        }

        let result = TcpListenerBuilder::build("127.0.0.1", &port.to_string());

        assert!(result.is_err());
    }
}
