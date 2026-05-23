use proxy2_signal_decision_fabric::config::ProxyConfig;

#[test]
fn test_config_from_env_defaults() {
    let config = ProxyConfig::from_env();
    assert_eq!(config.xsub_endpoint, "tcp://127.0.0.1:5563");
    assert_eq!(config.xpub_model, "tcp://127.0.0.1:5564");
    assert_eq!(config.xpub_strategy, "tcp://127.0.0.1:5565");
    assert_eq!(config.xpub_risk, "tcp://127.0.0.1:5566");
    assert_eq!(config.xpub_monitoring, "tcp://127.0.0.1:5567");
    assert_eq!(config.hwm, 10000);
    assert_eq!(config.verbose, false);
}

#[test]
fn test_config_xpub_endpoints_count() {
    let config = ProxyConfig::default();
    let endpoints = config.xpub_endpoints();
    assert_eq!(endpoints.len(), 4);
}

#[test]
fn test_config_endpoint_format() {
    let config = ProxyConfig::default();
    assert!(config.xsub_endpoint.starts_with("tcp://"));
    assert!(config.xpub_model.starts_with("tcp://"));
    assert!(config.xpub_strategy.starts_with("tcp://"));
    assert!(config.xpub_risk.starts_with("tcp://"));
    assert!(config.xpub_monitoring.starts_with("tcp://"));
}

#[test]
fn test_config_hwm_positive() {
    let config = ProxyConfig::default();
    assert!(config.hwm > 0);
}
