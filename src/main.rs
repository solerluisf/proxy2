mod config;
mod adapters;
mod ports;

use config::ProxyConfig;
use adapters::zmq_proxy::SignalDecisionProxy;

#[tokio::main]
async fn main() {
    println!("Starting Proxy 2 - Signal Decision Fabric");

    let config = ProxyConfig::from_env();

    println!("XSUB endpoint: {}", config.xsub_endpoint);
    println!("XPUB Model endpoint: {}", config.xpub_model);
    println!("XPUB Strategy endpoint: {}", config.xpub_strategy);
    println!("XPUB Risk endpoint: {}", config.xpub_risk);
    println!("XPUB Monitoring endpoint: {}", config.xpub_monitoring);
    println!("HWM: {}", config.hwm);
    println!("Verbose: {}", config.verbose);
    println!("Replay Buffer: {} (size: {})", config.enable_replay, config.replay_buffer_size);
    println!("Metrics Interval: {}s", config.metrics_interval_secs);

    let mut proxy = SignalDecisionProxy::new(
        config.xsub_endpoint.clone(),
        config.xpub_endpoints(),
    )
    .with_hwm(config.hwm)
    .with_verbose(config.verbose);

    if config.enable_replay {
        proxy = proxy.with_replay_buffer(config.replay_buffer_size);
        println!("Replay buffer enabled with size {}", config.replay_buffer_size);
    }

    let metrics = proxy.metrics().clone();

    if config.metrics_interval_secs > 0 {
        let metrics_clone = metrics.clone();
        let interval = config.metrics_interval_secs;
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(interval));
                println!("{}", metrics_clone.report());
            }
        });
    }

    println!("Proxy initialized. Starting proxy loop...");

    if let Err(e) = proxy.run() {
        eprintln!("Proxy failed: {}", e);
        std::process::exit(1);
    }
}
