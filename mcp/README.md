# MCP 說明 / MCP status

## 誠實標示 / Honest status

**本專案未內建 MCP（Model Context Protocol）server**，也未隨專案發布
任何 MCP wrapper。Agent 目前應透過 [`../SKILL.md`](../SKILL.md) 與
[`../docs/API.md`](../docs/API.md) 以 HTTP API（`http://127.0.0.1:8890`）
操作本服務。

This project does **not** ship a built-in MCP server or wrapper. Use the
HTTP API described in `../docs/API.md` (see also `../SKILL.md`).

## 建議 tool 映射 / Suggested tool mapping

若自行以 HTTP-to-MCP wrapper 包裝，建議映射如下（唯讀與寫入分開，
寫入類 tool 應要求使用者確認）：

| 建議 tool | 對應 API | 唯讀？ |
|---|---|---|
| `pdf_reviewer_health` | `GET /api/health` | 是 |
| `pdf_reviewer_list_docs` | `GET /api/docs` | 是 |
| `pdf_reviewer_download_doc` | `GET /api/docs/{id}` | 是 |
| `pdf_reviewer_get_review` | `GET /api/reviews/{id}` | 是 |
| `pdf_reviewer_upload_doc` | `POST /api/docs?name=<檔名>`（body 為 PDF bytes） | 否，需確認 |
| `pdf_reviewer_put_review` | `PUT /api/reviews/{id}`（整份覆寫，先 GET 合併） | 否，需確認 |
| `pdf_reviewer_delete_doc` | `DELETE /api/docs/{id}`（不可逆） | 否，需確認 |

注意：上傳/下載為 binary，wrapper 需處理 base64 或本機檔案路徑轉換；
意見 PUT 為整份覆寫，tool 說明中應明示「先讀後寫」。

## Wrapper 設定範例 / Example wrapper config

以下僅為**範例**，使用通用 HTTP-to-MCP wrapper 的概念設定；
**未隨專案發布、未經本專案測試**，實際欄位依你選用的 wrapper 而定，
請勿直接複製後假設可用：

```json
{
  "mcpServers": {
    "pdf-reviewer": {
      "command": "<your-http-to-mcp-wrapper>",
      "args": ["--base-url", "http://127.0.0.1:8890"],
      "env": {}
    }
  }
}
```

- 服務只綁 127.0.0.1 且無登入驗證，wrapper 應與服務跑在同一台主機，
  不要把 API 經 wrapper 直接暴露到區網/網際網路。
- 寫入與刪除 tool 建議在 MCP client 端設為需人工核准。
