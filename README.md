# PDF 審查意見系統（pdf-reviewer）

把單檔 HTML 版 PDF 審查意見工具改成 Rust 單一服務：前端沿用原 UI 與全部功能，
後端（axum）負責 PDF 上傳儲存與審查意見持久化，關掉瀏覽器再開也能接續審查。

- 創作者：HHHuang（原單檔 HTML 版，開發日期 2026/3/30）
- 授權：MIT（見 [LICENSE](LICENSE)）

## 功能

前端（`src/index.html`，編譯時內嵌進 binary）：

- pdf.js 逐頁檢視、縮放、拖放或點擊開啟 PDF
- 文字選取複製
- 底線＋意見：選取文字加紅色底線，旁邊出現 callout 意見框
- 貼注：點選頁面位置放置便利貼式意見
- 本頁整體意見（右側面板，Ctrl+Enter 送出）
- 意見清單：跳頁、刪除、編輯（callout 內編輯）
- 另存 PDF：pdf-lib 把標註燒入 PDF，並在最前面插入「審查意見彙整表」頁
- 匯出 CSV（頁碼、類型、內容，含 BOM 可直接用 Excel 開）

後端持久化（本 Rust 版新增）：

- 開啟 PDF 時自動上傳後端；同檔名＋同大小視為同一文件，自動載入既有意見
- 意見新增／編輯／刪除後自動存回後端（debounce 600ms）
- 「📁 文件清單」可重新開啟或刪除已上傳文件（含其意見）
- 後端不可用時自動 fallback 純前端模式（原單檔行為，意見只存在本頁記憶體）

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
（`underline`／`note`／`comment`）、`text`、`time`，底線另含 `selText`、
`pctRects`、錨點百分比座標，貼注／頁面意見含 `xPct`／`yPct`
（皆為頁面相對座標，縮放不影響位置）。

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
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now pdf-reviewer.service
```

## 限制

- 前端 pdf.js／pdf-lib 與字型走 CDN（cdnjs／Google Fonts），**離線時無法開啟 PDF**；
  後端與意見存取本身不需網路。要完全離線需把函式庫改為內嵌（未做）。
- 另存 PDF 的意見彙整表只產生一頁，意見太多時超出部分會註明參閱 CSV（原版行為）。
- 無登入驗證，設計為本機使用（只綁 127.0.0.1）；如需對外提供服務，
  請在前面加反向代理與存取控制，不要直接改綁 0.0.0.0。
- 同名同大小即視為同一文件：內容不同但檔名與大小恰好相同的 PDF 會被視為同一份。
