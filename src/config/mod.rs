use std::env;

pub struct ProxyConfig {
    pub xsub_endpoint: String,
    pub xpub_model: String,
    pub xpub_strategy: String,
    pub xpub_risk: String,
    pub xpub_monitoring: String,
    pub hwm: usize,
    pub verbose: bool,
    pub replay_buffer_size: usize,
    pub enable_replay: bool,
    pub metrics_interval_secs: u64,
}

fn env_var_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_var_parse<T: std::str::FromStr>(key: &str, default: T) -> T {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

impl ProxyConfig {
    pub fn from_env() -> Self {
        Self {
            xsub_endpoint: env_var_or("PROXY2_XSUB", "tcp://127.0.0.1:5563"),
            xpub_model: env_var_or("PROXY2_XPUB_MODEL", "tcp://127.0.0.1:5564"),
            xpub_strategy: env_var_or("PROXY2_XPUB_STRATEGY", "tcp://127.0.0.1:5565"),
            xpub_risk: env_var_or("PROXY2_XPUB_RISK", "tcp://127.0.0.1:5566"),
            xpub_monitoring: env_var_or("PROXY2_XPUB_MONITOR", "tcp://127.0.0.1:5567"),
            hwm: env_var_parse("PROXY2_HWM", 10000),
            verbose: env_var_parse("PROXY2_VERBOSE", false),
            replay_buffer_size: env_var_parse("PROXY2_REPLAY_BUFFER_SIZE", 10000),
            enable_replay: env_var_parse("PROXY2_ENABLE_REPLAY", false),
            metrics_interval_secs: env_var_parse("PROXY2_METRICS_INTERVAL", 30),
        }
    }

    pub fn xpub_endpoints(&self) -> Vec<String> {
        vec![
            self.xpub_model.clone(),
            self.xpub_strategy.clone(),
            self.xpub_risk.clone(),
            self.xpub_monitoring.clone(),
        ]
    }

    pub fn default() -> Self {
        Self {
            xsub_endpoint: "tcp://127.0.0.1:5563".to_string(),
            xpub_model: "tcp://127.0.0.1:5564".to_string(),
            xpub_strategy: "tcp://127.0.0.1:5565".to_string(),
            xpub_risk: "tcp://127.0.0.1:5566".to_string(),
            xpub_monitoring: "tcp://127.0.0.1:5567".to_string(),
            hwm: 10000,
            verbose: false,
            replay_buffer_size: 10000,
            enable_replay: false,
            metrics_interval_secs: 30,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ProxyConfig::default();
        assert_eq!(config.xsub_endpoint, "tcp://127.0.0.1:5563");
        assert_eq!(config.xpub_model, "tcp://127.0.0.1:5564");
        assert_eq!(config.xpub_strategy, "tcp://127.0.0.1:5565");
        assert_eq!(config.xpub_risk, "tcp://127.0.0.1:5566");
        assert_eq!(config.xpub_monitoring, "tcp://127.0.0.1:5567");
        assert_eq!(config.hwm, 10000);
        assert_eq!(config.verbose, false);
        assert_eq!(config.replay_buffer_size, 10000);
        assert_eq!(config.enable_replay, false);
        assert_eq!(config.metrics_interval_secs, 30);
    }

    #[test]
    fn test_xpub_endpoints() {
        let config = ProxyConfig::default();
        let endpoints = config.xpub_endpoints();
        assert_eq!(endpoints.len(), 4);
        assert_eq!(endpoints[0], "tcp://127.0.0.1:5564");
        assert_eq!(endpoints[1], "tcp://127.0.0.1:5565");
        assert_eq!(endpoints[2], "tcp://127.0.0.1:5566");
        assert_eq!(endpoints[3], "tcp://127.0.0.1:5567");
    }
}
