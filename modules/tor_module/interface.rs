// Extracted by logos-module-atlas from logos-co/logos-tor-module@8a2ff25e6229:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/rust-lib/src/glue.rs

pub trait TorModule: Send + Sync + 'static {
    /// `{ ok, state, progress, detail, socks, since, joinMs }`. `state` is idle, connecting,
    /// ready, blocked or failed; `progress` is the percent joined; `socks` is the SOCKS port,
    /// `socks5h://IP:PORT`, where it listens, else null (turned off); `since` is when the state
    /// began (unix ms); `joinMs` is how long the last start took to be ready. A module that
    /// asks starts Tor if it is idle, so it never reads idle itself, and counts as an app
    /// following Tor for 90 s.
    fn status(&self) -> String;
    /// Starts an HTTP request through Tor and answers `{ ok, request }` at once. `spec` is
    /// `{ method, url, headers: [[name, value]], http2, isolation, timeoutMs }` and `body` its
    /// bytes. https anywhere; plain http to onion services only. `http2` asks for HTTP/2 alone
    /// (gRPC). Requests with the same `isolation` share a circuit and a connection; with none
    /// each gets its own; no two modules ever share. Any module.
    fn request(&self, spec: String, body: Vec<u8>) -> String;
    /// `{ ok, state: "pending" }`, then once `{ ok, state: "done", status, headers, trailers,
    /// body (base64), http2 }` or `{ ok, state: "failed", error }`. The module that started
    /// the request alone may ask.
    fn response(&self, request: String) -> String;
    /// `{ ok, cancelled }`. The module that started the request alone may cancel it.
    fn cancel(&self, request: String) -> String;
    /// `{ ok, startedAt, sent, received, streams: { open, total }, files, memory,
    /// apps: [{ module, seenAt, active, sent, received, requests }], socks: { sent, received } }`:
    /// bytes into Tor and out of it and the Tor streams opened since `startedAt`; each module's
    /// share, and the SOCKS port's; Arti's files; this process's memory (null when unknown).
    /// The Tor app only.
    fn usage(&self) -> String;
    /// `{ ok, socks: { enabled, address, listening, error } }`. The Tor app only.
    fn settings(&self) -> String;
    /// Opens the SOCKS port for other programs at `address` (IP:PORT), or closes it, and
    /// saves the choice; the same reply as settings(). The Tor app only.
    fn set_socks(&self, enabled: bool, address: String) -> String;
    /// `{ ok, entries: [{ at, level, target, message }] }`: Arti's last `lines` log entries,
    /// INFO and up, oldest first. The Tor app only.
    fn log_tail(&self, lines: i64) -> String;
    /// Stops Arti and starts it again; requests and SOCKS streams in flight end. `{ ok }` once
    /// it is joining again. Starts an idle Tor. The Tor app only.
    fn reconnect(&self) -> String;
    /// Reconnects with Arti's state and directory cache deleted in between: new entry
    /// guards, and the directory downloaded again (about 7 MB). The Tor app only.
    fn forget_data(&self) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}
