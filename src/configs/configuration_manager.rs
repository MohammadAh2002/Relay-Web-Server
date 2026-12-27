use std::collections::HashMap;
use std::error::Error;
use std::fs;

pub struct ConfigurationManager {
    configurations: HashMap<String, serde_json::Value>,
}

impl ConfigurationManager {
    pub fn new(config_file: Option<&str>) -> Result<Self, Box<dyn Error>> {
        // Loads server configuration from JSON file
        let file: &str = config_file.unwrap_or("src/configs/DefaultConfigsFile.json");

        println!("Loading Server Configurations...");

        let contents = fs::read_to_string(file)?;

        let configurations: HashMap<String, serde_json::Value> = serde_json::from_str(&contents)?;

        let mut instance = Self { configurations };

        instance.clean_configurations();
        instance.apply_configurations_defaults();

        println!("Done Loading Server Configurations...");

        Ok(instance)
    }

    pub fn apply_configurations_defaults(&mut self) {
        // Sets default values for missing config keys
        self.configurations
            .entry("host".to_string())
            .or_insert(serde_json::json!("127.0.0.1"));

        self.configurations
            .entry("port".to_string())
            .or_insert(serde_json::json!("0"));

        self.configurations
            .entry("threads_number".to_string())
            .or_insert(serde_json::json!(Self::get_default_threads_number()));
    }

    pub fn get_value(&self, key: &str) -> Option<&serde_json::Value> {
        self.configurations.get(key)
    }

    pub fn clean_configurations(&mut self) {
        // Removes invalid configuration keys
        let allowed_configs = ["host", "port", "threads_number"];

        let invalid_keys: Vec<String> = self
            .configurations
            .keys()
            .filter(|key| !allowed_configs.contains(&key.as_str()))
            .cloned()
            .collect();

        for key in invalid_keys {
            self.configurations.remove(&key);
        }
    }

    pub fn get_default_threads_number() -> usize {
        // Returns number of CPU cores or 5 as fallback
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(5)
    }
}
