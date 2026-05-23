use crate::adapters::zmq_proxy::SignalDecisionProxy;

pub trait Proxy {
    fn run(&self) -> Result<(), Box<dyn std::error::Error>>;
    fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>>;
}

impl Proxy for SignalDecisionProxy {
    fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.run().map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
    }

    fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
