use relay_web_server::configs::configuration_manager::ConfigurationManager;
use std::error::Error;

fn manager_for_json(json: &str) -> Result<ConfigurationManager, Box<dyn Error>> {
    let file = tempfile::NamedTempFile::new()?;
    std::fs::write(file.path(), json)?;

    ConfigurationManager::new(Some(file.path().to_str().unwrap()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_configurations() {
        let result = manager_for_json(
            r#"{
                "host": "127.0.0.1",
                "port": "8080",
                "threads_number": 5
            }"#,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn fail_to_parse_configurations() {
        let result = manager_for_json(
            r#"{
                "host": "127.0.0.1"
                "port": "8080"
            }"#,
        );

        assert!(result.is_err());
    }

    #[test]
    fn missing_config_file_is_an_error() {
        let result = ConfigurationManager::new(Some("definitely/missing/config.json"));

        assert!(result.is_err());
    }

    #[test]
    fn test_cleaning_functionality() {
        let manager = manager_for_json(
            r#"{
                "host": "127.0.0.1",
                "port": "8080",
                "threads_number": 5,
                "ShoudBeDeleted": true
            }"#,
        )
        .unwrap();

        assert!(manager.get_value("ShoudBeDeleted").is_none());
        assert!(manager.get_value("host").is_some());
        assert!(manager.get_value("port").is_some());
        assert!(manager.get_value("threads_number").is_some());
        assert_eq!(manager.get_value("threads_number").unwrap(), 5);
    }

    #[test]
    fn test_defaults_are_applied_for_empty_config() {
        let manager = manager_for_json("{}").unwrap();

        assert_eq!(
            manager.get_value("host").unwrap().as_str(),
            Some("127.0.0.1")
        );
        assert_eq!(manager.get_value("port").unwrap().as_str(), Some("0"));
        assert_eq!(
            manager.get_value("threads_number").unwrap().as_u64(),
            Some(ConfigurationManager::get_default_threads_number() as u64)
        );
    }

    #[test]
    fn test_defaults_are_applied_for_partial_config() {
        let manager = manager_for_json(r#"{"host":"0.0.0.0"}"#).unwrap();

        assert_eq!(manager.get_value("host").unwrap().as_str(), Some("0.0.0.0"));
        assert_eq!(manager.get_value("port").unwrap().as_str(), Some("0"));
        assert!(
            manager
                .get_value("threads_number")
                .unwrap()
                .as_u64()
                .unwrap()
                > 0
        );
    }

    #[test]
    fn test_get_default_threads_number() {
        assert!(ConfigurationManager::get_default_threads_number() > 0);
    }
}
