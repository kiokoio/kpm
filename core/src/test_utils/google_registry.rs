//! A stand-in for Google Artifact Registry that keeps what is uploaded to it, so a test can
//! push and then pull.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

/// What the stand-in remembers.
#[derive(Default)]
struct State {
    /// The id and the bytes of each file, in the order they arrived.
    files: Vec<(String, Vec<u8>)>,
    /// The id of the file each started upload is for.
    sessions: Vec<String>,
    /// How each operation ended, and whether it has been asked after before.
    operations: Vec<(Value, bool)>,
    /// The request line and headers of each request.
    requests: Vec<String>,
}

/// The stand-in, which stops when it is dropped. It takes the token `token` and no other.
pub struct StandInRegistry {
    /// The URL to call in place of the registry.
    pub host: String,
    state: Arc<Mutex<State>>,
    server: JoinHandle<()>,
}

impl StandInRegistry {
    /// Starts a registry holding nothing.
    ///
    /// # Returns
    /// The registry.
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        // the real one has the version of the API in it too, which uploads put a path in front of
        let root = format!("http://{}", listener.local_addr().unwrap());
        let host = format!("{root}/v1");
        let state = Arc::new(Mutex::new(State::default()));
        let shared = state.clone();
        let server = tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let (head, body) = read_request(&mut stream).await;
                let (status, headers, answer) = shared.lock().unwrap().answer(&root, &head, body);
                let head = format!(
                    "HTTP/1.1 {status}\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n",
                    answer.len()
                );
                stream.write_all(head.as_bytes()).await.unwrap();
                stream.write_all(&answer).await.unwrap();
            }
        });
        Self {
            host,
            state,
            server,
        }
    }

    /// Gives the ids of the files on the registry, in the order they arrived.
    pub fn uploads(&self) -> Vec<String> {
        let state = self.state.lock().unwrap();
        state.files.iter().map(|(id, _)| id.clone()).collect()
    }

    /// Gives the bytes of a file, or `None` when it is not there.
    ///
    /// # Arguments
    /// * `id` - the id of the file, `<package>:<version>:<file name>`
    pub fn file(&self, id: &str) -> Option<Vec<u8>> {
        self.state.lock().unwrap().file(id)
    }

    /// Gives the request line and headers of every request so far.
    pub fn requests(&self) -> Vec<String> {
        self.state.lock().unwrap().requests.clone()
    }
}

impl Drop for StandInRegistry {
    fn drop(&mut self) {
        self.server.abort();
    }
}

impl State {
    fn file(&self, id: &str) -> Option<Vec<u8>> {
        let found = self.files.iter().find(|(file, _)| file == id);
        found.map(|(_, contents)| contents.clone())
    }

    /// Answers a request with a status, headers and a body.
    fn answer(&mut self, root: &str, head: &str, body: Vec<u8>) -> (&'static str, String, Vec<u8>) {
        self.requests.push(head.to_string());
        let mut words = head.split(' ');
        let (method, path) = (words.next().unwrap(), words.next().unwrap());
        let parent = "/projects/something-123456/locations/europe-west2";
        let none = String::new();
        if !head.contains("authorization: Bearer token\r\n") {
            let refusal = json!({"error": {"code": 403, "message": "Permission denied."}});
            return ("403 Forbidden", none, refusal.to_string().into_bytes());
        }

        let start = format!(
            "/resumable/upload/v1{parent}/repositories/test/genericArtifacts:create\
             ?uploadType=resumable"
        );
        if method == "POST" && path == start {
            let meta: Value = serde_json::from_slice(&body).unwrap();
            let part = |name: &str| meta[name].as_str().unwrap().to_string();
            self.sessions.push(format!(
                "{}:{}:{}",
                part("packageId"),
                part("versionId"),
                part("filename")
            ));
            let session = self.sessions.len() - 1;
            return (
                "200 OK",
                format!("location: {root}/session/{session}\r\n"),
                Vec::new(),
            );
        }
        if let ("PUT", Some(session)) = (method, path.strip_prefix("/session/")) {
            let id = self.sessions[session.parse::<usize>().unwrap()].clone();
            // as the real one does, a file already there is only reported by the operation
            let outcome = if self.file(&id).is_some() {
                json!({"error": {"code": 6, "message": "the file already exists"}})
            } else {
                self.files.push((id, body));
                json!({"response": {}})
            };
            self.operations.push((outcome, false));
            let name = format!("{}/operations/{}", &parent[1..], self.operations.len() - 1);
            let answer = json!({"operation": {"name": name}});
            return ("200 OK", none, answer.to_string().into_bytes());
        }
        if let Some(operation) = path.strip_prefix(&format!("/v1{parent}/operations/")) {
            let name = path["/v1/".len()..].to_string();
            let (outcome, asked) = &mut self.operations[operation.parse::<usize>().unwrap()];
            let mut answer = json!({"name": name});
            // the first time it is asked after, it is still going
            if *asked {
                answer = outcome.clone();
                answer["name"] = name.into();
                answer["done"] = true.into();
            }
            *asked = true;
            return ("200 OK", none, answer.to_string().into_bytes());
        }
        let download = path
            .strip_prefix(&format!("/v1{parent}/repositories/test/files/"))
            .and_then(|rest| rest.strip_suffix(":download?alt=media"));
        match download.and_then(|id| self.file(id)) {
            Some(contents) => ("200 OK", none, contents),
            None => ("404 Not Found", none, Vec::new()),
        }
    }
}

/// Reads a whole request from a connection.
///
/// # Arguments
/// * `stream` - the connection the request arrives on
///
/// # Returns
/// The request line and headers as text, and the bytes of the body.
async fn read_request(stream: &mut TcpStream) -> (String, Vec<u8>) {
    let mut received = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let read = stream.read(&mut chunk).await.unwrap();
        received.extend_from_slice(&chunk[..read]);
        let end = received
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .map(|position| position + 4);
        if let Some(end) = end {
            let head = String::from_utf8(received[..end].to_vec()).unwrap();
            let length: usize = head
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .map_or(0, |length| length.parse().unwrap());
            if received.len() >= end + length {
                return (head, received.split_off(end));
            }
        }
        assert!(read > 0, "the request stopped part way");
    }
}
