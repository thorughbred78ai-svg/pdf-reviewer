# pdf-reviewer API

依 `src/main.rs` 實際路由盤點（2026-12-25）。後端僅做 PDF 儲存與意見
JSON 持久化；PDF 渲染、標註呈現、另存 PDF（燒入標註＋彙整頁）與 CSV
匯出皆在前端（pdf.js / pdf-lib，CDN）。**無** OCR、文字擷取、搜尋、
摘要或使用者/權限端點。

Base URL：`http://127.0.0.1:8890`（`PORT` 環境變數可改埠；只綁
127.0.0.1；無登入驗證）。資料存於 `DATA_DIR`（預設 `data/`）：
`docs/{id}.pdf`、`docs/{id}.json`、`reviews/{id}.json`。
閒置 `IDLE_TIMEOUT_SECS`（預設 600）秒無請求程序自動退出，
配合 systemd socket activation 於下次連線喚醒；設 `0` 停用。

錯誤格式（多數端點）：HTTP 400 / 404 / 413 / 500，
body `{"error":"<中文訊息>"}`。

## 端點總覽

| 方法 | 路徑 | 說明 |
|---|---|---|
| GET | `/` | 內嵌前端頁面（HTML） |
| GET | `/api/health` | 健康檢查 |
| POST | `/api/docs?name=<檔名>` | 上傳 PDF |
| GET | `/api/docs` | 文件清單 |
| GET | `/api/docs/{id}` | 下載 PDF 原檔 |
| DELETE | `/api/docs/{id}` | 刪除文件與其意見 |
| GET | `/api/reviews/{id}` | 讀取意見 JSON |
| PUT | `/api/reviews/{id}` | 寫入（整份覆寫）意見 JSON |

## GET /api/health

```bash
curl -s http://127.0.0.1:8890/api/health
# {"ok":true,"service":"pdf-reviewer"}
```

## POST /api/docs?name=<檔名.pdf>

Body 為 PDF 原始 bytes（非 multipart）。檔名經消毒（去路徑與危險字元、
限長 180、須以 `.pdf` 結尾，中文檔名請 URL 編碼）；內容須以 `%PDF-`
開頭、上限 50MB。

```bash
curl -s -X POST --data-binary @report.pdf \
  "http://127.0.0.1:8890/api/docs?name=report.pdf"
```

- 新文件：`201 {"id":"<hex>","name":"report.pdf","size":12345,"uploaded_at":<unix秒>}`
- 同檔名＋同大小已存在：`200` 同上格式並多 `"deduped":true`，回既有
  `id`（不覆寫原檔；內容不同但同名同大小也會被視為同一份）。
- 錯誤：400 檔名不合法／內容為空／非 PDF；413 超過 50MB；500 儲存失敗。

## GET /api/docs

回文件資訊陣列，依 `uploaded_at` 新到舊排序（只列 PDF 檔實際存在者）：

```bash
curl -s http://127.0.0.1:8890/api/docs
# [{"id":"...","name":"report.pdf","size":12345,"uploaded_at":...}]
```

## GET /api/docs/{id}

下載 PDF 原檔：`Content-Type: application/pdf`，
`Content-Disposition: inline; filename="document.pdf"; filename*=UTF-8''<編碼檔名>`，
另有 `x-doc-name` header（URL 編碼的原始檔名）。
`id` 只允許英數字、`-`、`_`（≤64 字元），否則 400；不存在 404。

```bash
curl -s -o out.pdf http://127.0.0.1:8890/api/docs/<id>
```

## DELETE /api/docs/{id}

刪除該文件的 PDF、文件資訊與意見 JSON（不可逆）。
成功：`{"ok":true,"deleted":"<id>"}`；不存在 404；id 不合法 400。

## GET /api/reviews/{id}

回意見 JSON 原文（`application/json; charset=utf-8`）；
文件存在但尚無意見時回 `{"items":[],"idCtr":1}`；
文件不存在 404；id 不合法 400。

## PUT /api/reviews/{id}

整份覆寫意見 JSON（上限 10MB）。Body 須為 JSON 物件且含 `items` 陣列，
否則 400；文件不存在 404；成功 `{"ok":true}`。
後端不驗證 `items` 內部欄位，格式由前端定義：

```json
{
  "items": [
    {
      "id": 1,
      "page": 1,
      "type": "comment",
      "text": "請補充依據",
      "time": "2026-12-25 10:00",
      "category": "疑問",
      "status": "pending",
      "xPct": 0.85,
      "yPct": 0.05
    }
  ],
  "idCtr": 2
}
```

- `type`：`underline`（底線，另含 `selText`、`pctRects`、錨點百分比座標）、
  `note`（貼注，含 `xPct`/`yPct`）、`comment`（頁面意見，含 `xPct`/`yPct`）。
  座標皆為頁面相對值（0–1）。
- `category`：一般／重要／疑問／修正建議；`status`：`pending`／`replied`。
  舊資料缺這兩欄時前端自動補「一般／待處理」。
- 寫入前務必先 GET 既有意見、合併後再 PUT，並維持 `id` 不重複、
  `idCtr` 大於所有既有 `id`，否則會覆蓋或弄亂前端狀態。

## 安全注意事項

- 無登入、只綁 127.0.0.1：本機任何程序皆可讀寫刪。勿改綁 0.0.0.0
  直接對外；需遠端存取請加反向代理與存取控制。
- 寫入/刪除端點應由使用者確認後再呼叫；文件與意見可能含機密/個資，
  勿未經同意轉送外部服務。
