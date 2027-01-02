# Taiwan PDF Reviewer — Review comments that export cleanly

> **Maintenance status: frozen / 維護狀態：凍結。** No new features; security/dependency fixes only. For active development see [taiwan-pdf-zh-tw](https://github.com/thorughbred78ai-svg/taiwan-pdf-zh-tw) (Traditional Chinese PDF app (AGPL-3.0-only; this reviewer tool is MIT)). 本專案已凍結新功能，僅修安全與依賴問題；現役開發請見 [taiwan-pdf-zh-tw](https://github.com/thorughbred78ai-svg/taiwan-pdf-zh-tw)。


> **Pain point:** PDF review comments get lost in email threads. This annotates in a pdf.js viewer and exports annotated PDF plus CSV.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/pdf-reviewer && cd pdf-reviewer && cargo run --release → http://127.0.0.1:8890`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# PDF 審查意見系統（pdf-reviewer）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/pdf-reviewer)](https://github.com/thorughbred78ai-svg/pdf-reviewer/releases)
[![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust)](https://www.rust-lang.org/)

![PDF 審查意見系統主畫面 / Screenshot](docs/screenshot.png)

**快速啟動 / Quick start**（Linux x86_64 預編譯版 / prebuilt binary）：

```bash
curl -L https://github.com/thorughbred78ai-svg/pdf-reviewer/releases/download/v1.0.0/pdf-reviewer-v1.0.0-linux-x86_64.tar.gz | tar xz && ./pdf-reviewer
# 開啟 http://127.0.0.1:8890  (open in browser; PORT env var to change)
```

或由原始碼建置 / Or build from source: `cargo run --release`



把單檔 HTML 版 PDF 審查意見工具改成 Rust 單一服務：前端沿用原 UI 與全部功能，
後端（axum）負責 PDF 上傳儲存與審查意見持久化，關掉瀏覽器再開也能接續審查。

- 創作者：HHHuang（原單檔 HTML 版，開發日期 2026/3/30）
- 授權：MIT（見 [LICENSE](LICENSE)）
- 頁首已確認無機關標誌圖檔，僅文字標題與「審」字標記

## 語言切換

頁首有 **繁中 / EN** 按鈕，可即時切換繁體中文/English：介面字串（標題/標籤/按鈕/選項/placeholder/tooltip/結果表頭/錯誤訊息，以及另存 PDF 時繪製的審查意見彙整表）雙語，切換自動重繪意見清單，偏好存 localStorage（`pdf-reviewer-lang`）。儲存資料不變：使用者輸入的意見文字、檔名與 API 的 `category`/`status` 值維持原文（英文模式下，使用者文字中的已知介面詞彙可能以字典翻譯顯示，但存檔內容不變）。

## 功能

前端（`src/index.html`，編譯時內嵌進 binary）：

- pdf.js 逐頁檢視、縮放、點擊或拖放開啟 PDF（可拖放到視窗任一處）
- 未開檔時三步驟新手引導（開啟 PDF → 選取文字加意見 → 匯出）
- 左側欄：各頁縮圖（點選跳頁、目前頁高亮）與 PDF 目錄書籤（無目錄時顯示提示），可收合
- 全文搜尋：命中計數、上一筆／下一筆（Enter／Shift+Enter）、跳至命中頁並高亮定位
- 檢視：適應寬度／適應整頁、Ctrl+滾輪縮放、頁碼輸入跳頁
- 文字選取複製
- 底線＋意見：選取文字加紅色底線，旁邊出現 callout 意見框
- 貼注：點選頁面位置放置便利貼式意見（貼注／頁面意見 callout 可拖曳移動）
- 本頁整體意見（右側面板，Ctrl+Enter 送出）
- 意見分類（一般／重要／疑問／修正建議）與狀態（待處理／已回覆）：可切換、可依分類／狀態篩選
- 意見總覽：點選意見跳至該頁並閃爍高亮；刪除、編輯（callout 內編輯）
- 深色模式切換（localStorage 記憶）、快捷鍵說明（按 `?` 或「⌨ 快捷鍵」）、響應式窄螢幕側欄收合
- 另存 PDF：pdf-lib 把標註燒入 PDF，並在最前面插入「審查意見彙整表」頁
- 匯出 CSV（頁碼、類型、分類、狀態、內容，含 BOM 可直接用 Excel 開）

後端持久化（本 Rust 版新增）：

- 開啟 PDF 時自動上傳後端；同檔名＋同大小視為同一文件，自動載入既有意見
- 意見新增／編輯／刪除後自動存回後端（debounce 600ms）
- 「📁 文件清單」可重新開啟或刪除已上傳文件（含其意見）
- 後端不可用時自動 fallback 純前端模式（原單檔行為，意見只存在本頁記憶體）

## 2026-12-24 UI/UX 改版重點

參考 GitHub 同類專案的功能與介面慣例改版（僅借鏡功能設計，未複製程式碼）：

- [react-pdf-highlighter](https://github.com/agentcooper/react-pdf-highlighter)：
  意見總覽點選跳頁並高亮標示
- [react-pdf-highlighter-plus](https://github.com/DanielHolloway/react-pdf-highlighter-plus)：
  全文搜尋導覽、Ctrl+滾輪縮放、深色主題、可拖曳貼注
- [Stirling-PDF](https://github.com/Stirling-Tools/Stirling-PDF)：
  工具列分組、深色模式
- [PDF.js viewer](https://github.com/mozilla/pdf.js)：
  縮圖側欄、目錄書籤、適應寬度／整頁、快捷鍵

改版只動前端 `src/index.html`（1340 → 1916 行），後端 API 不變；
改版前原檔備份為 `src/index.html.bak-20261224`（不入 repo）。

## 架構

```
瀏覽器 ── http://127.0.0.1:8890 ── pdf-reviewer（Rust axum 單一 binary）
                                      ├─ GET /            內嵌前端頁面
                                      ├─ /api/docs        PDF 上傳／清單／下載／刪除
                                      └─ /api/reviews     意見 JSON 讀寫
                                      data/
                                      ├─ docs/{id}.pdf    上傳的 PDF 原檔
                                      ├─ docs/{id}.json   文件資訊（檔名/大小/時間）
                                      └─ reviews/{id}.json 審查意見
```

- 單一 binary、無資料庫；資料就是 `data/` 下的檔案，備份複製該目錄即可
- 只綁 `127.0.0.1:8890`（`PORT` 環境變數可改埠，`DATA_DIR` 可改資料目錄）
- 上傳防護：檔名消毒（去路徑與危險字元）、只收 `.pdf` 且檢查 `%PDF-` 檔頭、
  大小上限 50MB、文件 id 白名單驗證防路徑穿越、寫入採暫存檔＋rename 原子寫入

## API

| 方法 | 路徑 | 說明 |
|---|---|---|
| GET | `/` | 前端頁面（內嵌） |
| GET | `/api/health` | 健康檢查，回 `{"ok":true}` |
| POST | `/api/docs?name=<檔名>` | 上傳 PDF（body 為 PDF 原始 bytes）；同名同大小回既有文件並標 `deduped:true` |
| GET | `/api/docs` | 文件清單（新到舊） |
| GET | `/api/docs/{id}` | 下載 PDF 原檔（`X-Doc-Name` header 為 URL 編碼檔名） |
| DELETE | `/api/docs/{id}` | 刪除文件與其意見 |
| GET | `/api/reviews/{id}` | 讀取意見 JSON（無意見時回 `{"items":[],"idCtr":1}`） |
| PUT | `/api/reviews/{id}` | 寫入意見 JSON（須含 `items` 陣列，上限 10MB） |

意見 JSON 格式即前端 `items` 陣列：每筆含 `id`、`page`、`type`
（`underline`／`note`／`comment`）、`text`、`time`、`category`
（一般／重要／疑問／修正建議）、`status`（`pending` 待處理／`replied` 已回覆），
底線另含 `selText`、`pctRects`、錨點百分比座標，貼注／頁面意見含 `xPct`／`yPct`
（皆為頁面相對座標，縮放不影響位置）。`category`／`status` 為 2026-12-24 改版新增欄位，
舊資料缺欄位時前端自動補為「一般／待處理」，API 與舊格式完全相容。

## 建置與執行

需要 Rust（cargo）：

```bash
cargo build --release
./target/release/pdf-reviewer        # http://127.0.0.1:8890
PORT=9000 DATA_DIR=/path/to/data ./target/release/pdf-reviewer
```

systemd user service 範例（`~/.config/systemd/user/pdf-reviewer.service`）：

```ini
[Unit]
Description=PDF reviewer (Rust)
After=network.target

[Service]
WorkingDirectory=%h/projects/pdf-reviewer
ExecStart=%h/projects/pdf-reviewer/target/release/pdf-reviewer
Environment=PORT=8890
Environment=IDLE_TIMEOUT_SECS=600
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now pdf-reviewer.service
```

## systemd socket activation（閒置自動停）

程式支援 systemd socket activation（無額外依賴）：由 `pdf-reviewer.socket`
常駐監聽 `127.0.0.1:8890`，第一個連線進來才喚醒 `pdf-reviewer.service`
（systemd 以 fd 3 傳入 listening socket，程式偵測 `LISTEN_FDS` 後接手）；
閒置超過 `IDLE_TIMEOUT_SECS` 秒（service 預設 600，設 0 停用）程式自行
以 exit 0 結束（`Restart=on-failure` 不會重啟），socket 仍在，下次連線
再喚醒。直接執行 binary（無 `LISTEN_FDS`）則照常自行 bind。

unit 範例在 [`systemd/`](systemd/)：

```bash
cp systemd/pdf-reviewer.service systemd/pdf-reviewer.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now pdf-reviewer.service   # service 不要 enable
systemctl --user enable --now pdf-reviewer.socket     # 只 enable socket
curl http://127.0.0.1:8890/                   # 首次連線喚醒
```

## 限制

- 前端 pdf.js／pdf-lib 與字型走 CDN（cdnjs／Google Fonts），**離線時無法開啟 PDF**；
  後端與意見存取本身不需網路。要完全離線需把函式庫改為內嵌（未做）。
- 另存 PDF 的意見彙整表只產生一頁，意見太多時超出部分會註明參閱 CSV（原版行為）。
- 無登入驗證，設計為本機使用（只綁 127.0.0.1）；如需對外提供服務，
  請在前面加反向代理與存取控制，不要直接改綁 0.0.0.0。
- 同名同大小即視為同一文件：內容不同但檔名與大小恰好相同的 PDF 會被視為同一份。

## 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；以 `cargo build --release --no-default-features` 可改回系統分配器。小型服務建議設定環境變數 `MIMALLOC_ARENA_EAGER_COMMIT=0` 降低閒置 RSS。

---

## Telegram 查詢與推播範例

Telegram 查詢與推播範例：[`telegram/`](telegram/) 內含 Python 標準函式庫 bot（指令查詢＋`/subscribe` 訂閱推播去重），token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## English

# PDF Review Comment System (pdf-reviewer)

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/pdf-reviewer)](https://github.com/thorughbred78ai-svg/pdf-reviewer/releases)
[![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust)](https://www.rust-lang.org/)

![PDF Review Comment System screenshot](docs/screenshot.png)

**Quick start** (Linux x86_64 prebuilt binary):

```bash
curl -L https://github.com/thorughbred78ai-svg/pdf-reviewer/releases/download/v1.0.0/pdf-reviewer-v1.0.0-linux-x86_64.tar.gz | tar xz && ./pdf-reviewer
# Open http://127.0.0.1:8890  (PORT env var to change)
```

Or build from source: `cargo run --release`

Turns the single-file HTML PDF review-comment tool into a single Rust service: the
front end keeps the original UI and all features, while the back end (axum) stores
uploaded PDFs and persists review comments, so you can close the browser and resume
reviewing later.

- Creator: HHHuang (original single-file HTML version, developed 2026/3/30)
- License: MIT OR Apache-2.0 (see [LICENSE](LICENSE))
- The header has no agency logo image, only a text title and the "審" (review) mark

## Language

The page header has a **繁中 / EN** toggle for instant Traditional Chinese / English
switching. Interface text (titles, labels, buttons, options, placeholders, tooltips,
result headings, error messages, and the review-summary page drawn when saving a PDF)
is bilingual; switching re-renders the comment list, and the preference is stored in
`localStorage` (`pdf-reviewer-lang`). Stored data is never modified: comment text you
enter, file names, and the `category`/`status` values in the API stay in their original
form (in English mode, known interface words inside user-entered text may be shown
dictionary-translated, but the saved content is unchanged).

## Features

Front end (`src/index.html`, embedded into the binary at compile time):

- pdf.js page-by-page viewing, zooming, click or drag-and-drop to open a PDF (drop anywhere in the window)
- Three-step getting-started guide when no file is open (open PDF → select text and add comments → export)
- Left sidebar: page thumbnails (click to jump, current page highlighted) and PDF outline bookmarks (with a hint when there is no outline), collapsible
- Full-text search: match count, previous/next (Enter/Shift+Enter), jump to the matching page with highlighting
- Viewing: fit width / fit page, Ctrl+wheel zoom, page-number input to jump
- Text selection and copy
- Underline + comment: select text to add a red underline with a callout comment box beside it
- Notes: click a page position to place a sticky-note comment (note/page-comment callouts can be dragged)
- Overall page comment (right panel, Ctrl+Enter to submit)
- Comment categories (General / Important / Question / Suggested correction) and status (Pending / Replied): toggleable, filterable by category/status
- Comment overview: click a comment to jump to its page with a flashing highlight; delete, edit (inside the callout)
- Dark mode toggle (remembered in localStorage), keyboard-shortcut help (press `?` or "⌨ Shortcuts"), responsive narrow-screen sidebar collapse
- Save PDF as: pdf-lib burns annotations into the PDF and inserts a "Review Comment Summary" page at the front
- Export CSV (page, type, category, status, content; includes a BOM so Excel opens it directly)

Back-end persistence (new in this Rust version):

- Opening a PDF uploads it to the back end automatically; same file name + same size counts as the same document, and existing comments load automatically
- Comments are saved back to the back end automatically after add/edit/delete (600 ms debounce)
- "📁 Documents" reopens or deletes uploaded documents (including their comments)
- If the back end is unavailable, it falls back to front-end-only mode automatically (original single-file behavior; comments live only in page memory)

## 2026-12-24 UI/UX redesign highlights

Redesigned with reference to the features and interface conventions of similar GitHub
projects (design inspiration only; no code copied):

- [react-pdf-highlighter](https://github.com/agentcooper/react-pdf-highlighter):
  click a comment in the overview to jump to the page with highlighting
- [react-pdf-highlighter-plus](https://github.com/DanielHolloway/react-pdf-highlighter-plus):
  full-text search navigation, Ctrl+wheel zoom, dark theme, draggable notes
- [Stirling-PDF](https://github.com/Stirling-Tools/Stirling-PDF):
  toolbar grouping, dark mode
- [PDF.js viewer](https://github.com/mozilla/pdf.js):
  thumbnail sidebar, outline bookmarks, fit width/page, keyboard shortcuts

The redesign only touched the front end `src/index.html` (1340 → 1916 lines); the
back-end API is unchanged. The pre-redesign original was backed up as
`src/index.html.bak-20261224` (not in the repo).

## Architecture

```
Browser ── http://127.0.0.1:8890 ── pdf-reviewer (Rust axum single binary)
                                      ├─ GET /            embedded front-end page
                                      ├─ /api/docs        PDF upload/list/download/delete
                                      └─ /api/reviews     comment JSON read/write
                                      data/
                                      ├─ docs/{id}.pdf    uploaded PDF originals
                                      ├─ docs/{id}.json   document info (name/size/time)
                                      └─ reviews/{id}.json review comments
```

- Single binary, no database; data is just files under `data/` — copy that directory to back up
- Binds only `127.0.0.1:8890` (`PORT` env var changes the port, `DATA_DIR` changes the data directory)
- Upload protections: file-name sanitization (paths and dangerous characters removed), only `.pdf` accepted with a `%PDF-` header check, 50 MB size limit, document-id allowlist validation against path traversal, atomic writes via temp file + rename

## API

| Method | Path | Description |
|---|---|---|
| GET | `/` | Front-end page (embedded) |
| GET | `/api/health` | Health check, returns `{"ok":true}` |
| POST | `/api/docs?name=<file name>` | Upload a PDF (body is raw PDF bytes); same name+size returns the existing document with `deduped:true` |
| GET | `/api/docs` | Document list (newest first) |
| GET | `/api/docs/{id}` | Download the PDF original (`X-Doc-Name` header is the URL-encoded file name) |
| DELETE | `/api/docs/{id}` | Delete the document and its comments |
| GET | `/api/reviews/{id}` | Read comment JSON (returns `{"items":[],"idCtr":1}` when none) |
| PUT | `/api/reviews/{id}` | Write comment JSON (must contain an `items` array, 10 MB limit) |

The comment JSON format is the front-end `items` array: each entry has `id`, `page`,
`type` (`underline`/`note`/`comment`), `text`, `time`, `category`
(一般 General / 重要 Important / 疑問 Question / 修正建議 Suggested correction),
`status` (`pending` / `replied`); underlines also carry `selText`, `pctRects`, and
anchor percentage coordinates, notes/page comments carry `xPct`/`yPct` (all relative
to the page, so zoom does not affect positions). `category`/`status` were added in
the 2026-12-24 redesign; when old data lacks them the front end fills in
"General/Pending" automatically, so the API is fully compatible with the old format.

## Build and run

Requires Rust (cargo):

```bash
cargo build --release
./target/release/pdf-reviewer        # http://127.0.0.1:8890
PORT=9000 DATA_DIR=/path/to/data ./target/release/pdf-reviewer
```

Example systemd user service (`~/.config/systemd/user/pdf-reviewer.service`):

```ini
[Unit]
Description=PDF reviewer (Rust)
After=network.target

[Service]
WorkingDirectory=%h/projects/pdf-reviewer
ExecStart=%h/projects/pdf-reviewer/target/release/pdf-reviewer
Environment=PORT=8890
Environment=IDLE_TIMEOUT_SECS=600
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now pdf-reviewer.service
```

## systemd socket activation (auto-stop when idle)

The program supports systemd socket activation (no extra dependencies):
`pdf-reviewer.socket` keeps listening on `127.0.0.1:8890`, and the first connection
wakes `pdf-reviewer.service` (systemd passes the listening socket as fd 3; the
program detects `LISTEN_FDS` and takes over). After idling longer than
`IDLE_TIMEOUT_SECS` seconds (service default 600; set 0 to disable) the program exits
with code 0 (`Restart=on-failure` does not restart it); the socket remains and the
next connection wakes it again. Running the binary directly (no `LISTEN_FDS`) binds
normally as before.

Example units are in [`systemd/`](systemd/):

```bash
cp systemd/pdf-reviewer.service systemd/pdf-reviewer.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now pdf-reviewer.service   # do not enable the service
systemctl --user enable --now pdf-reviewer.socket     # enable only the socket
curl http://127.0.0.1:8890/                   # first connection wakes it
```

## Limitations

- Front-end pdf.js/pdf-lib and fonts come from CDNs (cdnjs/Google Fonts); **PDFs cannot be opened offline**. The back end and comment access themselves need no network. Full offline use would require embedding the libraries (not done).
- The saved PDF's comment summary is a single page; overflow comments are noted as "see the CSV export" (original behavior).
- No login authentication; designed for local use (binds 127.0.0.1 only). To serve externally, put a reverse proxy with access control in front; do not simply rebind to 0.0.0.0.
- Same name + same size counts as the same document: different PDFs that happen to share name and size are treated as one.

## Memory allocator

The global allocator is [mimalloc](https://github.com/microsoft/mimalloc) (feature
`mimalloc`, enabled by default); build with
`cargo build --release --no-default-features` to return to the system allocator. For
small services, setting `MIMALLOC_ARENA_EAGER_COMMIT=0` is recommended to lower idle RSS.

## AI Agent / Skill / MCP

供 AI agent 使用：[`SKILL.md`](SKILL.md)（觸發情境、啟動方式、端點表與
curl 範例、安全規則）、[`docs/API.md`](docs/API.md)（依實際路由盤點的
完整 API）、[`mcp/README.md`](mcp/README.md)（MCP 狀態與建議 tool 映射）。
本專案**未內建 MCP server**；agent 經本機 HTTP API
（`127.0.0.1:8890`，無登入）操作，寫入/刪除端點須經使用者確認，
後端無 OCR/文字擷取端點。

For AI agents: see [`SKILL.md`](SKILL.md) (triggers, startup, endpoint
table with curl examples, safety rules), [`docs/API.md`](docs/API.md)
(full API inventoried from the actual routes) and
[`mcp/README.md`](mcp/README.md) (MCP status and suggested tool mapping).
No built-in MCP server; agents use the local HTTP API
(127.0.0.1:8890, no auth), write/delete endpoints require user
confirmation, and there is no OCR/text-extraction endpoint.

## Telegram query & push example

Telegram query & push example: [`telegram/`](telegram/) contains a standard-library Python bot (command queries plus `/subscribe` subscription pushes with dedup); token via environment only, chat-ID allow-list — see [telegram/README.md](telegram/README.md).

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

## Batch C flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖磚服務，PMTiles 不適用，明示 cannot_judge，不假造。
- 離線行為：本機服務（127.0.0.1:8890）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png（本批以本機 headless Chromium 重拍，見 FLAGSHIP-PARITY）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。
