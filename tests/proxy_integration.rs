use std::thread;
use std::time::Duration;

#[test]
fn test_proxy_forwards_feature_events() {
    let ctx = zmq::Context::new();

    let xsub = ctx.socket(zmq::XSUB).unwrap();
    xsub.bind("tcp://127.0.0.1:5570").unwrap();

    let xpub = ctx.socket(zmq::XPUB).unwrap();
    xpub.bind("tcp://127.0.0.1:5571").unwrap();
    xpub.set_xpub_verbose(true).unwrap();

    thread::spawn(move || {
        zmq::proxy(&xsub, &xpub).unwrap();
    });

    thread::sleep(Duration::from_millis(100));

    let pub_socket = ctx.socket(zmq::PUB).unwrap();
    pub_socket.connect("tcp://127.0.0.1:5570").unwrap();

    thread::sleep(Duration::from_millis(100));

    let sub_socket = ctx.socket(zmq::SUB).unwrap();
    sub_socket.connect("tcp://127.0.0.1:5571").unwrap();
    sub_socket.set_subscribe(b"service.feature.").unwrap();

    thread::sleep(Duration::from_millis(200));

    pub_socket.send("service.feature.snapshot.AAPL", zmq::SNDMORE).unwrap();
    pub_socket.send("feature_data", 0).unwrap();

    let mut topic = String::new();
    let mut data = String::new();

    let topic_msg = sub_socket.recv_string(0).unwrap().unwrap();
    topic.push_str(&topic_msg);

    let data_msg = sub_socket.recv_string(0).unwrap().unwrap();
    data.push_str(&data_msg);

    assert_eq!(topic, "service.feature.snapshot.AAPL");
    assert_eq!(data, "feature_data");
}

#[test]
fn test_proxy_forwards_inference_events() {
    let ctx = zmq::Context::new();

    let xsub = ctx.socket(zmq::XSUB).unwrap();
    xsub.bind("tcp://127.0.0.1:5572").unwrap();

    let xpub = ctx.socket(zmq::XPUB).unwrap();
    xpub.bind("tcp://127.0.0.1:5573").unwrap();
    xpub.set_xpub_verbose(true).unwrap();

    thread::spawn(move || {
        zmq::proxy(&xsub, &xpub).unwrap();
    });

    thread::sleep(Duration::from_millis(100));

    let pub_socket = ctx.socket(zmq::PUB).unwrap();
    pub_socket.connect("tcp://127.0.0.1:5572").unwrap();

    thread::sleep(Duration::from_millis(100));

    let sub_socket = ctx.socket(zmq::SUB).unwrap();
    sub_socket.connect("tcp://127.0.0.1:5573").unwrap();
    sub_socket.set_subscribe(b"service.model.").unwrap();

    thread::sleep(Duration::from_millis(200));

    pub_socket.send("service.model.inference.TSLA", zmq::SNDMORE).unwrap();
    pub_socket.send("inference_data", 0).unwrap();

    let topic_msg = sub_socket.recv_string(0).unwrap().unwrap();
    let data_msg = sub_socket.recv_string(0).unwrap().unwrap();

    assert_eq!(topic_msg, "service.model.inference.TSLA");
    assert_eq!(data_msg, "inference_data");
}

#[test]
fn test_proxy_handles_subscriptions() {
    let ctx = zmq::Context::new();

    let xsub = ctx.socket(zmq::XSUB).unwrap();
    xsub.bind("tcp://127.0.0.1:5574").unwrap();

    let xpub = ctx.socket(zmq::XPUB).unwrap();
    xpub.bind("tcp://127.0.0.1:5575").unwrap();
    xpub.set_xpub_verbose(true).unwrap();

    let sub_event_socket = ctx.socket(zmq::PAIR).unwrap();
    sub_event_socket.bind("inproc://sub-events").unwrap();

    let proxy_thread = thread::spawn(move || {
        let event_forwarder = zmq::Context::new().socket(zmq::PAIR).unwrap();
        event_forwarder.connect("inproc://sub-events").unwrap();

        zmq::proxy(&xsub, &xpub).unwrap();
    });

    thread::sleep(Duration::from_millis(100));

    let sub_socket = ctx.socket(zmq::SUB).unwrap();
    sub_socket.connect("tcp://127.0.0.1:5575").unwrap();
    sub_socket.set_subscribe(b"service.feature.").unwrap();

    thread::sleep(Duration::from_millis(200));

    let _ = sub_event_socket.recv_msg(zmq::DONTWAIT);

    let _ = proxy_thread;
}

#[test]
fn test_proxy_multiple_subscribers() {
    let ctx = zmq::Context::new();

    let xsub = ctx.socket(zmq::XSUB).unwrap();
    xsub.bind("tcp://127.0.0.1:5576").unwrap();

    let xpub = ctx.socket(zmq::XPUB).unwrap();
    xpub.bind("tcp://127.0.0.1:5577").unwrap();
    xpub.set_xpub_verbose(true).unwrap();

    thread::spawn(move || {
        zmq::proxy(&xsub, &xpub).unwrap();
    });

    thread::sleep(Duration::from_millis(100));

    let pub_socket = ctx.socket(zmq::PUB).unwrap();
    pub_socket.connect("tcp://127.0.0.1:5576").unwrap();

    thread::sleep(Duration::from_millis(100));

    let sub1 = ctx.socket(zmq::SUB).unwrap();
    sub1.connect("tcp://127.0.0.1:5577").unwrap();
    sub1.set_subscribe(b"service.").unwrap();

    let sub2 = ctx.socket(zmq::SUB).unwrap();
    sub2.connect("tcp://127.0.0.1:5577").unwrap();
    sub2.set_subscribe(b"service.").unwrap();

    thread::sleep(Duration::from_millis(200));

    pub_socket.send("service.strategy.intent.MSFT", zmq::SNDMORE).unwrap();
    pub_socket.send("intent_data", 0).unwrap();

    let topic1 = sub1.recv_string(0).unwrap().unwrap();
    let _data1 = sub1.recv_string(0).unwrap().unwrap();

    let topic2 = sub2.recv_string(0).unwrap().unwrap();
    let _data2 = sub2.recv_string(0).unwrap().unwrap();

    assert_eq!(topic1, "service.strategy.intent.MSFT");
    assert_eq!(topic2, "service.strategy.intent.MSFT");
}

#[test]
fn test_proxy_subscription_tracking() {
    let ctx = zmq::Context::new();

    let xsub = ctx.socket(zmq::XSUB).unwrap();
    xsub.bind("tcp://127.0.0.1:5578").unwrap();

    let xpub = ctx.socket(zmq::XPUB).unwrap();
    xpub.bind("tcp://127.0.0.1:5579").unwrap();
    xpub.set_xpub_verbose(true).unwrap();

    thread::spawn(move || {
        zmq::proxy(&xsub, &xpub).unwrap();
    });

    thread::sleep(Duration::from_millis(100));

    let sub_socket = ctx.socket(zmq::SUB).unwrap();
    sub_socket.connect("tcp://127.0.0.1:5579").unwrap();
    sub_socket.set_subscribe(b"service.model.inference.").unwrap();

    thread::sleep(Duration::from_millis(200));

    sub_socket.set_unsubscribe(b"service.model.inference.").unwrap();

    thread::sleep(Duration::from_millis(200));
}
