//! Local servers that stand in for Google Artifact Registry in tests.
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

/// Reads a request from a connection up to the end of its headers.
///
/// # Arguments
/// * `stream` - the connection the request arrives on
///
/// # Returns
/// The request line and headers as text.
async fn read_request(stream: &mut TcpStream) -> String {
    let mut received = Vec::new();
    let mut chunk = [0u8; 1024];
    while !received.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = stream.read(&mut chunk).await.unwrap();
        if read == 0 {
            break;
        }
        received.extend_from_slice(&chunk[..read]);
    }
    String::from_utf8(received).unwrap()
}

/// Stands in for the registry: answers one request per body given, in order. A listing is
/// answered with the bytes of its JSON, a download with the bytes of the file.
///
/// # Arguments
/// * `bodies` - the bodies to answer with, one per request expected
///
/// # Returns
/// The URL to call in place of the registry, and a handle yielding the requests as they
/// arrived.
pub async fn serve_bytes(bodies: Vec<Vec<u8>>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());

    let handle = tokio::spawn(async move {
        let mut requests = Vec::new();
        for body in bodies {
            let (mut stream, _) = listener.accept().await.unwrap();
            let request = read_request(&mut stream).await;
            let head = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).await.unwrap();
            stream.write_all(&body).await.unwrap();
            requests.push(request);
        }
        requests
    });
    (base, handle)
}

/// Stands in for the registry's listing calls: answers one request per JSON body given, in
/// order.
///
/// # Arguments
/// * `bodies` - the JSON bodies to answer with, one per request expected
///
/// # Returns
/// The URL to call in place of the registry, and a handle yielding the requests as they
/// arrived.
pub async fn serve(bodies: Vec<&'static str>) -> (String, JoinHandle<Vec<String>>) {
    serve_bytes(
        bodies
            .into_iter()
            .map(|body| body.as_bytes().to_vec())
            .collect(),
    )
    .await
}

/// Stands in for the registry's download call: answers one request with the bytes given.
///
/// # Arguments
/// * `body` - the bytes to answer with
///
/// # Returns
/// The URL to call in place of the registry, and a handle yielding the request as it arrived.
pub async fn serve_once(body: Vec<u8>) -> (String, JoinHandle<String>) {
    let (base, requests) = serve_bytes(vec![body]).await;
    let handle = tokio::spawn(async move {
        let mut requests = requests.await.unwrap();
        requests.remove(0)
    });
    (base, handle)
}
