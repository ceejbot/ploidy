//! Redirect policy tests for the generated Petstore v3 client.
//!
//! The Petstore spec documents no redirect responses, so `Client::new`
//! follows a redirect only to the origin that sent it. These tests run the
//! client against local sockets, because the policy is a closure that only
//! `reqwest` can call. Two listeners on different ports are two origins.

use std::{
    io::{ErrorKind, Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

use petstore_v3_client::{Client, Error};

#[tokio::test]
async fn test_client_follows_redirect_to_same_origin() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();

    // Redirects the first request to another path on this origin, answers
    // the second, and returns what the second one sent.
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buf = [0; 1024];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            match stream.read(&mut buf).unwrap() {
                0 => break,
                n => request.extend_from_slice(&buf[..n]),
            }
        }
        stream
            .write_all(
                b"HTTP/1.1 301 Moved Permanently\r\n\
                  Location: /moved/store/inventory\r\n\
                  Content-Length: 0\r\n\
                  Connection: close\r\n\r\n",
            )
            .unwrap();
        drop(stream);

        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            match stream.read(&mut buf).unwrap() {
                0 => break,
                n => request.extend_from_slice(&buf[..n]),
            }
        }
        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\n\
                  Content-Type: application/json\r\n\
                  Content-Length: 15\r\n\
                  Connection: close\r\n\r\n\
                  {\"available\":7}",
            )
            .unwrap();
        String::from_utf8(request).unwrap()
    });

    let client = Client::new(format!("http://{addr}"))
        .unwrap()
        .with_sensitive_header("x-api-key", "decafbad")
        .unwrap();
    let inventory = client.get_inventory().await.unwrap();
    assert_eq!(inventory.get("available"), Some(&7));

    // The same origin still gets the client's headers.
    let request = server.join().unwrap();
    assert!(
        request.starts_with("GET /moved/store/inventory "),
        "expected a request for the new path; got `{request}`"
    );
    assert!(
        request.to_ascii_lowercase().contains("x-api-key: decafbad"),
        "expected the API key header; got `{request}`"
    );
}

#[tokio::test]
async fn test_client_refuses_redirect_to_another_origin() {
    let origin = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin_addr = origin.local_addr().unwrap();
    let other = TcpListener::bind("127.0.0.1:0").unwrap();
    let other_addr = other.local_addr().unwrap();

    // Redirects the request to the other listener.
    let server = thread::spawn(move || {
        let (mut stream, _) = origin.accept().unwrap();
        let mut request = Vec::new();
        let mut buf = [0; 1024];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            match stream.read(&mut buf).unwrap() {
                0 => break,
                n => request.extend_from_slice(&buf[..n]),
            }
        }
        stream
            .write_all(
                format!(
                    "HTTP/1.1 302 Found\r\n\
                     Location: http://{other_addr}/store/inventory\r\n\
                     Content-Length: 0\r\n\
                     Connection: close\r\n\r\n"
                )
                .as_bytes(),
            )
            .unwrap();
    });

    let client = Client::new(format!("http://{origin_addr}"))
        .unwrap()
        .with_sensitive_header("x-api-key", "decafbad")
        .unwrap();
    // The other listener never answers, so a client that followed the
    // redirect would wait on it; the timeout turns that into a failure.
    let result = tokio::time::timeout(Duration::from_secs(5), client.get_inventory()).await;
    server.join().unwrap();

    let Ok(Err(Error::Transport(err))) = result else {
        panic!("expected a transport error; got `{result:?}`");
    };
    assert!(
        err.is_redirect(),
        "expected a redirect error; got `{err:?}`"
    );

    // A client that followed the redirect would have connected before
    // `get_inventory()` returned, so nothing is waiting to be accepted.
    other.set_nonblocking(true).unwrap();
    let Err(err) = other.accept() else {
        panic!("expected no connection to the other origin");
    };
    assert_eq!(err.kind(), ErrorKind::WouldBlock);
}
