use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct ReplayMessage {
    pub topic: String,
    pub payload: Vec<u8>,
    pub timestamp: std::time::SystemTime,
}

#[derive(Clone)]
pub struct ReplayBuffer {
    buffer: Arc<Mutex<VecDeque<ReplayMessage>>>,
    max_size: usize,
}

impl ReplayBuffer {
    pub fn new(max_size: usize) -> Self {
        Self {
            buffer: Arc::new(Mutex::new(VecDeque::with_capacity(max_size))),
            max_size,
        }
    }

    pub fn push(&self, topic: String, payload: Vec<u8>) {
        let msg = ReplayMessage {
            topic,
            payload,
            timestamp: std::time::SystemTime::now(),
        };
        if let Ok(mut buf) = self.buffer.lock() {
            if buf.len() >= self.max_size {
                buf.pop_front();
            }
            buf.push_back(msg);
        }
    }

    pub fn get_all(&self) -> Vec<ReplayMessage> {
        self.buffer.lock().unwrap().iter().cloned().collect()
    }

    pub fn get_by_topic(&self, prefix: &str) -> Vec<ReplayMessage> {
        self.buffer
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.topic.starts_with(prefix))
            .cloned()
            .collect()
    }

    pub fn len(&self) -> usize {
        self.buffer.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.lock().unwrap().is_empty()
    }

    pub fn clear(&self) {
        self.buffer.lock().unwrap().clear();
    }

    pub fn max_size(&self) -> usize {
        self.max_size
    }
}

impl Default for ReplayBuffer {
    fn default() -> Self {
        Self::new(1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replay_buffer_initial_state() {
        let buffer = ReplayBuffer::new(100);
        assert_eq!(buffer.len(), 0);
        assert!(buffer.is_empty());
        assert_eq!(buffer.max_size(), 100);
    }

    #[test]
    fn test_push_and_get_all() {
        let buffer = ReplayBuffer::new(100);
        buffer.push("service.feature.snapshot.AAPL".to_string(), vec![1, 2, 3]);
        buffer.push("service.model.inference.TSLA".to_string(), vec![4, 5, 6]);
        assert_eq!(buffer.len(), 2);
        let all = buffer.get_all();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].topic, "service.feature.snapshot.AAPL");
        assert_eq!(all[1].topic, "service.model.inference.TSLA");
    }

    #[test]
    fn test_get_by_topic() {
        let buffer = ReplayBuffer::new(100);
        buffer.push("service.feature.snapshot.AAPL".to_string(), vec![1]);
        buffer.push("service.feature.update.AAPL".to_string(), vec![2]);
        buffer.push("service.model.inference.TSLA".to_string(), vec![3]);
        let feature_msgs = buffer.get_by_topic("service.feature.");
        assert_eq!(feature_msgs.len(), 2);
        let model_msgs = buffer.get_by_topic("service.model.");
        assert_eq!(model_msgs.len(), 1);
    }

    #[test]
    fn test_max_size_enforcement() {
        let buffer = ReplayBuffer::new(3);
        buffer.push("msg1".to_string(), vec![1]);
        buffer.push("msg2".to_string(), vec![2]);
        buffer.push("msg3".to_string(), vec![3]);
        buffer.push("msg4".to_string(), vec![4]);
        assert_eq!(buffer.len(), 3);
        let all = buffer.get_all();
        assert_eq!(all[0].topic, "msg2");
        assert_eq!(all[1].topic, "msg3");
        assert_eq!(all[2].topic, "msg4");
    }

    #[test]
    fn test_clear() {
        let buffer = ReplayBuffer::new(100);
        buffer.push("msg1".to_string(), vec![1]);
        buffer.push("msg2".to_string(), vec![2]);
        assert_eq!(buffer.len(), 2);
        buffer.clear();
        assert_eq!(buffer.len(), 0);
        assert!(buffer.is_empty());
    }

    #[test]
    fn test_default_buffer() {
        let buffer = ReplayBuffer::default();
        assert_eq!(buffer.max_size(), 1000);
    }
}
