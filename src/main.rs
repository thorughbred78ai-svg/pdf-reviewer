// PDF 審查意見系統 Rust 服務：axum 單一 binary，內嵌前端頁面。
// 前端沿用原單檔 HTML（pdf.js 逐頁檢視/底線+意見/貼注/頁面意見，
// pdf-lib 另存 PDF 燒入標註＋意見彙整頁，匯出 CSV）；
// 後端負責 PDF 上傳儲存與意見 JSON 持久化，意見變更由前端 debounce 自動存回。
// 後端不可用時前端自動 fallback 純前端模式（原單檔行為）。

// 全域記憶體分配器：mimalloc（Microsoft 維護，小體積、高效能；
// 可用 --no-default-features 關閉，改回系統分配器）。
#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_PDF_BYTES: usize = 50 * 1024 * 1024; // 50 MB
const MAX_REVIEW_BYTES: usize = 10 * 1024 * 1024; // 10 MB
const INDEX_HTML: &str = include_str!("index.html");

#[derive(Clone)]
struct AppState {
    data_dir: PathBuf,
    write_lock: Arc<Mutex<()>>,
}

#[derive(Serialize, Deserialize, Clone)]
struct DocMeta {
    id: String,
    name: String,
    size: u64,
    uploaded_at: u64, // unix seconds
    #[serde(default, skip_serializing_if = "is_false")]
    deduped: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Deserialize)]
struct UploadQuery {
    name: Option<String>,
}

fn err(status: StatusCode, msg: &str) -> Response {
    (status, Json(serde_json::json!({ "error": msg }))).into_response()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

fn new_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{:x}{:x}", nanos, seq)
}

/// id 只允許英數字、-、_，杜絕路徑穿越。
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// 檔名消毒：去路徑、去控制字元與危險字元、限長、只收 .pdf。
fn sanitize_name(raw: &str) -> Option<String> {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("").trim();
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect();
    let cleaned = cleaned.trim().trim_start_matches('.').trim().to_string();
    if cleaned.is_empty() || cleaned.len() > 180 {
        return None;
    }
    if !cleaned.to_lowercase().ends_with(".pdf") {
        return None;
    }
    Some(cleaned)
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

impl AppState {
    fn docs_dir(&self) -> PathBuf {
        self.data_dir.join("docs")
    }
    fn reviews_dir(&self) -> PathBuf {
        self.data_dir.join("reviews")
    }
    fn pdf_path(&self, id: &str) -> PathBuf {
        self.docs_dir().join(format!("{}.pdf", id))
    }
    fn meta_path(&self, id: &str) -> PathBuf {
        self.docs_dir().join(format!("{}.json", id))
    }
    fn review_path(&self, id: &str) -> PathBuf {
        self.reviews_dir().join(format!("{}.json", id))
    }
    fn read_meta(&self, id: &str) -> Option<DocMeta> {
        let text = std::fs::read_to_string(self.meta_path(id)).ok()?;
        serde_json::from_str(&text).ok()
    }
    fn list_metas(&self) -> Vec<DocMeta> {
        let mut metas = Vec::new();
        if let Ok(entries) = std::fs::read_dir(self.docs_dir()) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        if let Ok(meta) = serde_json::from_str::<DocMeta>(&text) {
                            if self.pdf_path(&meta.id).exists() {
                                metas.push(meta);
                            }
                        }
                    }
                }
            }
        }
        metas.sort_by(|a, b| b.uploaded_at.cmp(&a.uploaded_at).then(b.id.cmp(&a.id)));
        metas
    }
}

/// 原子寫入：先寫暫存檔再 rename，避免中斷留下半截檔案。
fn atomic_write(path: &PathBuf, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "ok": true, "service": "pdf-reviewer" }))
}

/// POST /api/docs?name=<檔名>，body 為 PDF 原始 bytes。
/// 同檔名＋同大小視為同一文件，回傳既有 id（deduped=true），前端藉此載入既有意見。
async fn upload_doc(
    State(state): State<AppState>,
    Query(q): Query<UploadQuery>,
    body: Bytes,
) -> Response {
    let name = match q.name.as_deref().and_then(sanitize_name) {
        Some(n) => n,
        None => return err(StatusCode::BAD_REQUEST, "檔名不合法或非 .pdf 檔案"),
    };
    if body.is_empty() {
        return err(StatusCode::BAD_REQUEST, "檔案內容為空");
    }
    if body.len() > MAX_PDF_BYTES {
        return err(StatusCode::PAYLOAD_TOO_LARGE, "檔案超過 50MB 上限");
    }
    if !body.starts_with(b"%PDF-") {
        return err(StatusCode::BAD_REQUEST, "內容不是有效的 PDF（缺 %PDF- 檔頭）");
    }
    let _guard = match state.write_lock.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if let Some(existing) = state
        .list_metas()
        .into_iter()
        .find(|m| m.name == name && m.size == body.len() as u64)
    {
        let mut meta = existing;
        meta.deduped = true;
        return (StatusCode::OK, Json(meta)).into_response();
    }
    let id = new_id();
    if let Err(e) = atomic_write(&state.pdf_path(&id), &body) {
        return err(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("儲存 PDF 失敗：{}", e),
        );
    }
    let meta = DocMeta {
        id: id.clone(),
        name,
        size: body.len() as u64,
        uploaded_at: now_secs(),
        deduped: false,
    };
    let meta_json = serde_json::to_string_pretty(&meta).unwrap_or_default();
    if let Err(e) = atomic_write(&state.meta_path(&id), meta_json.as_bytes()) {
        let _ = std::fs::remove_file(state.pdf_path(&id));
        return err(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("儲存文件資訊失敗：{}", e),
        );
    }
    (StatusCode::CREATED, Json(meta)).into_response()
}

async fn list_docs(State(state): State<AppState>) -> Json<Vec<DocMeta>> {
    Json(state.list_metas())
}

async fn download_doc(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    if !valid_id(&id) {
        return err(StatusCode::BAD_REQUEST, "文件 id 不合法");
    }
    let meta = match state.read_meta(&id) {
        Some(m) => m,
        None => return err(StatusCode::NOT_FOUND, "找不到文件"),
    };
    match std::fs::read(state.pdf_path(&id)) {
        Ok(bytes) => {
            let mut headers = HeaderMap::new();
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/pdf"),
            );
            let disposition = format!(
                "inline; filename=\"document.pdf\"; filename*=UTF-8''{}",
                percent_encode(&meta.name)
            );
            if let Ok(v) = HeaderValue::from_str(&disposition) {
                headers.insert(header::CONTENT_DISPOSITION, v);
            }
            if let Ok(v) = HeaderValue::from_str(&percent_encode(&meta.name)) {
                headers.insert("x-doc-name", v);
            }
            (headers, bytes).into_response()
        }
        Err(_) => err(StatusCode::NOT_FOUND, "文件檔案不存在"),
    }
}

async fn delete_doc(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    if !valid_id(&id) {
        return err(StatusCode::BAD_REQUEST, "文件 id 不合法");
    }
    let _guard = match state.write_lock.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if state.read_meta(&id).is_none() {
        return err(StatusCode::NOT_FOUND, "找不到文件");
    }
    let _ = std::fs::remove_file(state.pdf_path(&id));
    let _ = std::fs::remove_file(state.meta_path(&id));
    let _ = std::fs::remove_file(state.review_path(&id));
    Json(serde_json::json!({ "ok": true, "deleted": id })).into_response()
}

async fn get_review(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    if !valid_id(&id) {
        return err(StatusCode::BAD_REQUEST, "文件 id 不合法");
    }
    if state.read_meta(&id).is_none() {
        return err(StatusCode::NOT_FOUND, "找不到文件");
    }
    match std::fs::read_to_string(state.review_path(&id)) {
        Ok(text) => (
            [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
            text,
        )
            .into_response(),
        Err(_) => Json(serde_json::json!({ "items": [], "idCtr": 1 })).into_response(),
    }
}

async fn put_review(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    if !valid_id(&id) {
        return err(StatusCode::BAD_REQUEST, "文件 id 不合法");
    }
    if body.len() > MAX_REVIEW_BYTES {
        return err(StatusCode::PAYLOAD_TOO_LARGE, "意見 JSON 超過 10MB 上限");
    }
    let value: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return err(StatusCode::BAD_REQUEST, "意見內容不是有效的 JSON"),
    };
    if !value.is_object() || !value.get("items").map(|v| v.is_array()).unwrap_or(false) {
        return err(StatusCode::BAD_REQUEST, "意見 JSON 格式不符（需含 items 陣列）");
    }
    let _guard = match state.write_lock.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if state.read_meta(&id).is_none() {
        return err(StatusCode::NOT_FOUND, "找不到文件");
    }
    let text = serde_json::to_string_pretty(&value).unwrap_or_default();
    match atomic_write(&state.review_path(&id), text.as_bytes()) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("儲存意見失敗：{}", e),
        ),
    }
}


// systemd socket activation + idle auto-exit (no extra dependencies).
static LAST_ACTIVITY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn idle_now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

async fn track_activity(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    next.run(req).await
}

fn spawn_idle_exit() {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    let timeout: u64 = std::env::var("IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    if timeout == 0 {
        return;
    }
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(timeout.min(5).max(1)));
        let last = LAST_ACTIVITY.load(std::sync::atomic::Ordering::Relaxed);
        if idle_now_secs().saturating_sub(last) >= timeout {
            println!("idle timeout ({timeout}s) reached, exiting");
            std::process::exit(0);
        }
    });
}

async fn make_listener(addr: &str) -> std::io::Result<tokio::net::TcpListener> {
    // systemd socket activation is Unix-only; on other platforms (e.g.
    // Windows CI) always bind the address ourselves.
    #[cfg(unix)]
    {
        let listen_fds: i32 = std::env::var("LISTEN_FDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if listen_fds >= 1 {
            use std::os::unix::io::FromRawFd;
            // SAFETY: systemd socket activation passes the listening socket as fd 3.
            let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
            std_listener.set_nonblocking(true)?;
            return tokio::net::TcpListener::from_std(std_listener);
        }
    }
    tokio::net::TcpListener::bind(&addr).await
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8890);
    let data_dir = PathBuf::from(
        std::env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string()),
    );
    let state = AppState {
        data_dir: data_dir.clone(),
        write_lock: Arc::new(Mutex::new(())),
    };
    for dir in [state.docs_dir(), state.reviews_dir()] {
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("無法建立資料目錄 {:?}：{}", dir, e);
            std::process::exit(1);
        }
    }

    let app = Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/docs", post(upload_doc).get(list_docs))
        .route("/api/docs/{id}", get(download_doc).delete(delete_doc))
        .route("/api/reviews/{id}", get(get_review).put(put_review))
        .layer(DefaultBodyLimit::max(MAX_PDF_BYTES + 1024 * 1024))
        .with_state(state);

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| format!("127.0.0.1:{port}"));
    let listener = match make_listener(&addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("無法綁定 {}：{}", addr, e);
            std::process::exit(1);
        }
    };
    println!(
        "pdf-reviewer listening on http://{} (data: {:?})",
        addr, data_dir
    );
    spawn_idle_exit();
    let app = app.layer(axum::middleware::from_fn(track_activity));
    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("服務結束：{}", e);
        std::process::exit(1);
    }
}
