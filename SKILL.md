---
name: pdf-reviewer
description: >-
  Use when the user wants to upload, list, download or delete a PDF in the local
  pdf-reviewer service, or read / add / update PDF review comments (審查意見)
  stored by it, e.g. 「把這份 PDF 上傳到審查系統」「列出已上傳文件」
  「讀取某文件的審查意見」「幫我新增一則頁面意見」. Local HTTP API on
  127.0.0.1:8890; no login. Not for OCR, PDF text extraction or summarising a
  PDF — the backend has no such endpoint.
---

# pdf-reviewer — AI Agent Skill

## 用途 / Purpose

本機 PDF 審查意見系統（Rust axum 單一 binary，MIT，創作者 HHHuang）。
後端只負責 **PDF 上傳儲存與審查意見 JSON 持久化**；逐頁檢視、底線/貼注/
頁面意見的呈現、另存 PDF 燒入標註與 CSV 匯出都在瀏覽器前端
（pdf.js / pdf-lib，CDN 載入）。Agent 透過 HTTP API 操作文件與意見，
**沒有** OCR、文字擷取、全文搜尋或摘要端點——要讀 PDF 內容須先下載原檔，
再用 agent 自己的工具處理。

Local PDF review-comment system. The backend only persists uploaded PDFs and
review-comment JSON; rendering, annotation UI, annotated-PDF export and CSV
export run in the browser. There is no OCR / text-extraction / search API.

## 安裝與啟動 / Install & run

預編譯版（Linux x86_64，GitHub Release v1.0.0）：

```bash
curl -L https://github.com/thorughbred78ai-svg/pdf-reviewer/releases/download/v1.0.0/pdf-reviewer-v1.0.0-linux-x86_64.tar.gz | tar xz
./pdf-reviewer            # http://127.0.0.1:8890
```

或由原始碼建置（需 Rust / cargo）：

```bash
git clone https://github.com/thorughbred78ai-svg/pdf-reviewer.git
cd pdf-reviewer
cargo build --release
./target/release/pdf-reviewer
```

- 預設綁 `127.0.0.1:8890`；`PORT` 改埠、`DATA_DIR` 改資料目錄（預設 `data/`）。
- 閒置自動退出：`IDLE_TIMEOUT_SECS` 預設 600 秒無請求即 exit 0
  （配合 systemd socket activation，下次連線再喚醒）；常駐請設
  `IDLE_TIMEOUT_SECS=0`。Agent 連不上時先確認服務/ socket 是否啟動，
  不要假設資料遺失。
- 健康檢查：`curl http://127.0.0.1:8890/api/health`
  → `{"ok":true,"service":"pdf-reviewer"}`

## API 端點 / Endpoints

完整規格見 [`docs/API.md`](docs/API.md)。以下 `BASE=http://127.0.0.1:8890`。

| 方法 | 路徑 | 說明 | 寫入？ |
|---|---|---|---|
| GET | `/` | 內嵌前端頁面 | 否 |
| GET | `/api/health` | 健康檢查 | 否 |
| POST | `/api/docs?name=<檔名.pdf>` | 上傳 PDF（body 為原始 bytes） | **是** |
| GET | `/api/docs` | 文件清單（新到舊） | 否 |
| GET | `/api/docs/{id}` | 下載 PDF 原檔 | 否 |
| DELETE | `/api/docs/{id}` | 刪除文件與其意見（不可逆） | **是** |
| GET | `/api/reviews/{id}` | 讀取意見 JSON | 否 |
| PUT | `/api/reviews/{id}` | 整份覆寫意見 JSON | **是** |

### curl 範例 / Examples

```bash
BASE=http://127.0.0.1:8890

# 健康檢查 / health
curl -s $BASE/api/health

# 上傳（檔名需 URL 編碼、須為 .pdf、上限 50MB、檢查 %PDF- 檔頭）
curl -s -X POST --data-binary @report.pdf \
  "$BASE/api/docs?name=report.pdf"
# → 201 {"id":"...","name":"report.pdf","size":12345,"uploaded_at":...}
# 同檔名＋同大小視為同一文件 → 200 且 "deduped":true，回既有 id

# 文件清單 / list
curl -s $BASE/api/docs

# 下載原檔 / download
curl -s -o out.pdf $BASE/api/docs/<id>

# 讀意見（無意見時回 {"items":[],"idCtr":1}）
curl -s $BASE/api/reviews/<id>

# 寫意見：整份覆寫，必須先 GET、合併後再 PUT，不可只送新增的一筆
curl -s -X PUT -H 'Content-Type: application/json' \
  -d '{"items":[{"id":1,"page":1,"type":"comment","text":"請補充依據","time":"2026-12-25 10:00","category":"疑問","status":"pending","xPct":0.85,"yPct":0.05}],"idCtr":2}' \
  $BASE/api/reviews/<id>

# 刪除文件與意見（不可逆，執行前必須經使用者確認）
curl -s -X DELETE $BASE/api/docs/<id>
```

## 輸入輸出 / Input & output

- 上傳輸入：PDF 原始 bytes（非 multipart）；輸出文件資訊
  `{id, name, size, uploaded_at}`，重複上傳多 `deduped:true`。
- 意見 JSON：`{"items":[...],"idCtr":<int>}`，上限 10MB，須含 `items` 陣列。
  每筆常用欄位：`id`、`page`（1 起）、`type`
  （`underline` 底線／`note` 貼注／`comment` 頁面意見）、`text`、`time`、
  `category`（一般／重要／疑問／修正建議）、`status`
  （`pending`／`replied`）；底線另有 `selText`、`pctRects` 與錨點座標，
  貼注/頁面意見有 `xPct`/`yPct`（頁面相對座標 0–1）。後端只驗證 JSON
  為物件且含 `items` 陣列，不驗證每筆欄位——寫錯格式前端可能顯示異常，
  agent 應沿用 GET 回來的既有結構、只增改必要欄位，並維持 `id` 不重複、
  `idCtr` 大於所有既有 `id`。
- 錯誤回應：`{"error":"<訊息>"}` 搭配 400 / 404 / 413 / 500。

## 限制與安全 / Limits & safety

- **只綁 127.0.0.1、無登入驗證**：任何能連到該埠的本機程序都能讀寫刪。
  不要改綁 `0.0.0.0` 或直接對外公開；需遠端存取時加反向代理與存取控制。
- **寫入端點（POST 上傳、PUT 意見、DELETE）執行前須經使用者確認**，
  尤其 DELETE 會同時刪 PDF 與意見且不可逆；PUT 是整份覆寫，
  未先 GET 合併會洗掉既有意見。
- PDF 與意見可能含機密或個資：agent 不應把下載內容或意見全文轉送到
  外部服務，除非使用者明確要求；回報時只摘述必要部分。
- 上限：PDF 50MB、意見 JSON 10MB；同名同大小即去重（內容不同但
  檔名與大小恰好相同會被誤認為同一份）。
- 前端 pdf.js / pdf-lib 與字型走 CDN，離線時瀏覽器無法開啟 PDF；
  後端 API 本身不需網路。
- 本專案**未內建 MCP server**，見 [`mcp/README.md`](mcp/README.md)。

## English summary

`pdf-reviewer` is a local-only (127.0.0.1:8890, no auth) Rust service that
stores uploaded PDFs (≤50 MB) and their review comments as JSON. Agents can
list/download documents and read comments freely; uploading, overwriting
comments (PUT replaces the whole set — GET and merge first) and deleting
require explicit user confirmation. No OCR/text-extraction endpoint exists.
See `docs/API.md` for the full API and `mcp/README.md` for MCP status
(no built-in MCP server).
