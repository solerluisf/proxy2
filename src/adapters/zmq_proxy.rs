use zmq;
use crate::adapters::metrics::Metrics;
use crate::adapters::replay_buffer::ReplayBuffer;

pub struct SignalDecisionProxy {
    xsub_endpoint: String,
    xpub_endpoints: Vec<String>,
    hwm: usize,
    verbose: bool,
    metrics: Metrics,
    replay_buffer: Option<ReplayBuffer>,
}

impl SignalDecisionProxy {
    pub fn new(xsub_endpoint: String, xpub_endpoints: Vec<String>) -> Self {
        Self {
            xsub_endpoint,
            xpub_endpoints,
            hwm: 10000,
            verbose: false,
            metrics: Metrics::new(),
            replay_buffer: None,
        }
    }

    pub fn with_hwm(mut self, hwm: usize) -> Self {
        self.hwm = hwm;
        self
    }

    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    pub fn with_replay_buffer(mut self, size: usize) -> Self {
        self.replay_buffer = Some(ReplayBuffer::new(size));
        self
    }

    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }

    pub fn replay_buffer(&self) -> Option<&ReplayBuffer> {
        self.replay_buffer.as_ref()
    }

    pub fn run(&self) -> Result<(), zmq::Error> {
        let hwm_i32 = self.hwm as i32;

        for xpub_ep in &self.xpub_endpoints {
            let xsub_ep = self.xsub_endpoint.clone();
            let hwm = hwm_i32;
            let verbose = self.verbose;
            let xpub_ep = xpub_ep.clone();
            let _metrics = self.metrics.clone();
            let _replay = self.replay_buffer.clone();

            std::thread::spawn(move || {
                let ctx = zmq::Context::new();
                let frontend = match ctx.socket(zmq::XSUB) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("Failed to create XSUB socket: {}", e);
                        return;
                    }
                };
                if let Err(e) = frontend.bind(&xsub_ep) {
                    eprintln!("Failed to bind XSUB: {}", e);
                    return;
                }
                if let Err(e) = frontend.set_sndhwm(hwm) {
                    eprintln!("Failed to set SNDHWM: {}", e);
                }
                if let Err(e) = frontend.set_rcvhwm(hwm) {
                    eprintln!("Failed to set RCVHWM: {}", e);
                }

                let backend = match ctx.socket(zmq::XPUB) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("Failed to create XPUB socket: {}", e);
                        return;
                    }
                };
                if let Err(e) = backend.bind(&xpub_ep) {
                    eprintln!("Failed to bind XPUB: {}", e);
                    return;
                }
                if let Err(e) = backend.set_sndhwm(hwm) {
                    eprintln!("Failed to set SNDHWM: {}", e);
                }
                if let Err(e) = backend.set_rcvhwm(hwm) {
                    eprintln!("Failed to set RCVHWM: {}", e);
                }
                if let Err(e) = backend.set_xpub_verbose(verbose) {
                    eprintln!("Failed to set XPUB verbose: {}", e);
                }

                if let Err(e) = zmq::proxy(&frontend, &backend) {
                    eprintln!("Proxy thread error: {}", e);
                }
            });
        }

        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_creation() {
        let proxy = SignalDecisionProxy::new(
            "tcp://127.0.0.1:5563".to_string(),
            vec!["tcp://127.0.0.1:5564".to_string()],
        );
        assert_eq!(proxy.xsub_endpoint, "tcp://127.0.0.1:5563");
        assert_eq!(proxy.xpub_endpoints.len(), 1);
    }

    #[test]
    fn test_proxy_with_hwm() {
        let proxy = SignalDecisionProxy::new(
            "tcp://127.0.0.1:5563".to_string(),
            vec!["tcp://127.0.0.1:5564".to_string()],
        )
        .with_hwm(5000);
        assert_eq!(proxy.hwm, 5000);
    }

    #[test]
    fn test_proxy_with_verbose() {
        let proxy = SignalDecisionProxy::new(
            "tcp://127.0.0.1:5563".to_string(),
            vec!["tcp://127.0.0.1:5564".to_string()],
        )
        .with_verbose(true);
        assert_eq!(proxy.verbose, true);
    }

    #[test]
    fn test_proxy_multiple_endpoints() {
        let proxy = SignalDecisionProxy::new(
            "tcp://127.0.0.1:5563".to_string(),
            vec![
                "tcp://127.0.0.1:5564".to_string(),
                "tcp://127.0.0.1:5565".to_string(),
                "tcp://127.0.0.1:5566".to_string(),
            ],
        );
        assert_eq!(proxy.xpub_endpoints.len(), 3);
    }

    #[test]
    fn test_proxy_with_replay_buffer() {
        let proxy = SignalDecisionProxy::new(
            "tcp://127.0.0.1:5563".to_string(),
            vec!["tcp://127.0.0.1:5564".to_string()],
        )
        .with_replay_buffer(5000);
        assert!(proxy.replay_buffer().is_some());
        assert_eq!(proxy.replay_buffer().unwrap().max_size(), 5000);
    }

    #[test]
    fn test_proxy_without_replay_buffer() {
        let proxy = SignalDecisionProxy::new(
            "tcp://127.0.0.1:5563".to_string(),
            vec!["tcp://127.0.0.1:5564".to_string()],
        );
        assert!(proxy.replay_buffer().is_none());
    }

    #[test]
    fn test_proxy_metrics_access() {
        let proxy = SignalDecisionProxy::new(
            "tcp://127.0.0.1:5563".to_string(),
            vec!["tcp://127.0.0.1:5564".to_string()],
        );
        let metrics = proxy.metrics();
        assert_eq!(metrics.messages_in(), 0);
        assert_eq!(metrics.messages_out(), 0);
    }
}
