# PDF 審查意見系統（pdf-reviewer）

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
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
