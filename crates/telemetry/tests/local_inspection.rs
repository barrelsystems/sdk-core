#![cfg(feature = "local-inspection")]
use barrel_telemetry_core::local_inspection::{
    Client, Error, Options, Resolution, MAX_BATCH_BYTES,
};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc,
    time::{Duration, Instant},
};

fn outcome(client: &Client) -> barrel_telemetry_core::local_inspection::DeliveryResult {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(result) = client.take_result() {
            return result;
        }
        assert!(Instant::now() < deadline, "delivery did not finish");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn decodes_chunked_ack_without_waiting_for_connection_close() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let (done, wait) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut request = Vec::new();
        let mut byte = [0];
        while !request.ends_with(b"\r\n\r\n") {
            socket.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        let mut body = [0; 2];
        socket.read_exact(&mut body).unwrap();
        assert_eq!(&body, b"{}");
        assert!(!String::from_utf8(request)
            .unwrap()
            .to_lowercase()
            .contains("authorization:"));
        let ack = r#"{"protocolVersion":1,"batchId":"one"}"#;
        write!(
            socket,
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{ack}\r\n0\r\n\r\n",
            ack.len()
        )
        .unwrap();
        let _ = wait.recv_timeout(Duration::from_secs(3));
    });
    let client = Client::open(port).unwrap();
    assert!(client.enqueue("one".into(), "{}".into()));
    let result = outcome(&client);
    done.send(()).unwrap();
    worker.join().unwrap();
    assert!(result.accepted, "{:?}", result.error);
    assert_eq!(client.status().delivered, 1);
}

#[test]
fn rejects_redirects_wrong_ack_and_oversized_response() {
    for (status, body, expected) in [
        ("302 Found", "", "redirect"),
        (
            "200 OK",
            r#"{"protocolVersion":1,"batchId":"other"}"#,
            "ack",
        ),
        ("200 OK", &"x".repeat(2049), "size"),
    ] {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let client = Client::open(listener.local_addr().unwrap().port()).unwrap();
        let response = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nLocation: http://127.0.0.1:1/\r\n\r\n{body}", body.len());
        let worker = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = Vec::new();
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") {
                socket.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
            }
            let mut body = [0; 2];
            socket.read_exact(&mut body).unwrap();
            socket.write_all(response.as_bytes()).unwrap();
        });
        assert!(client.enqueue("one".into(), "{}".into()));
        let result = outcome(&client);
        assert!(!result.accepted, "{expected}");
        if expected == "ack" {
            assert!(matches!(result.error, Some(Error::AcknowledgementMismatch)));
        }
        worker.join().unwrap();
    }
}

#[test]
fn admission_and_size_limits_do_not_require_a_receiver() {
    let client = Client::with_admission(1, || false).unwrap();
    assert!(!client.enqueue("big".into(), "x".repeat(MAX_BATCH_BYTES + 1)));
    assert!(client.enqueue("paused".into(), "{}".into()));
    assert!(matches!(outcome(&client).error, Some(Error::Paused)));
    assert_eq!(client.status().dropped, 1);
    assert_eq!(client.status().failed, 1);
}

#[test]
fn explicit_options_override_environment_and_require_a_destination() {
    assert!(Options {
        enabled: Some(false),
        port: None
    }
    .resolve(Resolution {
        has_cloud_token: false
    })
    .is_err());
    assert!(Options {
        enabled: Some(true),
        port: Some(0)
    }
    .resolve(Resolution {
        has_cloud_token: false
    })
    .is_err());
    let destination = Options {
        enabled: Some(true),
        port: Some(12345),
    }
    .resolve(Resolution {
        has_cloud_token: false,
    })
    .unwrap();
    assert!(destination.enabled);
    assert!(!destination.cloud_enabled);
    assert_eq!(destination.port, 12345);
}

#[test]
fn unread_completions_apply_backpressure_without_losing_outcomes() {
    let client = Client::with_admission(1, || false).unwrap();
    for id in 0..4 {
        assert!(client.enqueue(id.to_string(), "{}".into()));
    }
    std::thread::sleep(Duration::from_millis(20));
    assert!(!client.enqueue("fifth".into(), "{}".into()));
    let flushed = client.flush(Duration::from_secs(1));
    assert_eq!(flushed.pending, 0);
    assert_eq!(
        flushed
            .outcomes
            .iter()
            .map(|r| r.batch_id.as_str())
            .collect::<Vec<_>>(),
        ["0", "1", "2", "3"]
    );
    assert!(client.enqueue("again".into(), "{}".into()));
    assert_eq!(client.flush(Duration::from_secs(1)).outcomes.len(), 1);
}

#[test]
fn partial_flush_does_not_lose_unfinished_outcomes() {
    let (release, wait) = mpsc::channel();
    let client = Client::with_admission(1, move || {
        wait.recv().unwrap();
        false
    })
    .unwrap();
    assert!(client.enqueue("pending".into(), "{}".into()));
    let start = Instant::now();
    let flushed = client.flush(Duration::from_millis(10));
    assert_eq!(flushed.pending, 1);
    assert!(flushed.outcomes.is_empty());
    assert!(start.elapsed() < Duration::from_secs(1));
    release.send(()).unwrap();
    let flushed = client.flush(Duration::from_secs(1));
    assert_eq!(flushed.pending, 0);
    assert_eq!(flushed.outcomes[0].batch_id, "pending");
}
