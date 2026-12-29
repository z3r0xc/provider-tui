use provider_core::config::Provider;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    thread::{self, JoinHandle},
};

pub struct MockServer {
    address: SocketAddr,
    thread: Option<JoinHandle<()>>,
}

pub fn provider(address: SocketAddr) -> Provider {
    Provider {
        name: "local".into(),
        base_url: format!("http://{address}/v1"),
        api_key: "test-only-key".into(),
    }
}

impl MockServer {
    pub fn start(responses: Vec<&str>) -> Self {
        assert_eq!(
            responses.len() % 3,
            0,
            "each response needs status, content type and body"
        );
        let responses = responses
            .chunks_exact(3)
            .map(|response| {
                let body = response[2];
                format!(
                    "{}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    response[0],
                    response[1],
                    body.len(),
                    body
                )
            })
            .collect();
        Self::start_raw(responses)
    }

    pub fn start_raw(responses: Vec<String>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let thread = thread::spawn(move || {
            for response in responses {
                let (mut stream, _) = listener.accept().unwrap();
                read_request(&stream);
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        Self {
            address,
            thread: Some(thread),
        }
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn finish(mut self) {
        self.thread.take().unwrap().join().unwrap();
    }
}

fn read_request(stream: &TcpStream) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut content_length = 0usize;
    let mut line = String::new();
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            content_length = value.trim().parse().unwrap();
        }
    }
    assert!(
        line.trim().is_empty(),
        "request headers were not fully read"
    );
    let mut request_body = vec![0; content_length];
    reader.read_exact(&mut request_body).unwrap();
}
