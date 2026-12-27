# AI Workflow: cấu trúc dùng chung cho Claude / Codex / Antigravity

**Liên quan:** `AGENTS.md`, `CLAUDE.md`, `.agents/**`, `.claude/skills`, `.codex/skills`, `docx/**`
**Sơ đồ:** [archify/ai-workflow.html](../archify/ai-workflow.html)
**Cập nhật:** 2026-12-27

## 1. Mục đích

Nhiều AI agent làm chung một repo mà **không bị lệch rule**: chỉ có một nguồn rule/skill, một bộ nhớ chung (`docx/`), và cùng một quy trình test/debug/tài liệu.

## 2. Cấu trúc file

```text
AGENTS.md                 # Rule cốt lõi luôn bật (Antigravity + Codex tự đọc)
CLAUDE.md                 # "@AGENTS.md" để Claude import cùng nội dung
.agents/                  # NGUỒN GỐC DUY NHẤT
├── rules/                # Rule chi tiết, đọc khi cần
│   ├── fe-module-structure.md
│   ├── fe-clean-code.md
│   ├── be-module-structure.md
│   ├── db-schema.md
│   └── workflow.md
└── skills/               # Quy trình theo từng việc
    ├── create-fe-module/   (+ scripts/new-module.ps1)
    ├── create-be-module/   (+ scripts/new-module.ps1)
    ├── db-migration/
    ├── test-playwright/
    ├── test-browser-agent/
    ├── debug/
    └── archify/            (bên thứ 3, v3.3.5)
.claude/skills  ──junction──▶ .agents/skills
.codex/skills   ──junction──▶ .agents/skills
docx/                     # Bộ nhớ chung của dev và agent
├── README.md   (mục lục)    ├── knowledge/
├── handoff.md               ├── debug/
                             └── archify/
```

## 3. Luồng hoạt động

1. **Bắt đầu phiên:** agent đọc `AGENTS.md`, rồi `docx/handoff.md`, rồi `docx/README.md`, và chỉ mở đúng file cần.
2. **Code:** FE theo `.agents/rules/fe-*.md`, tạo mới bằng skill `create-fe-module`. BE theo `be-module-structure.md` và `db-schema.md`, tạo bảng bằng `db-migration` rồi tạo module bằng `create-be-module`.
3. **Test:** tầng 1 Playwright (bắt buộc, cổng CI), tầng 2 browser agent (trực quan, khi đổi UI lớn).
4. **Bug:** skill `debug`: tra `docx/debug/`, tái hiện bằng test, tìm nguyên nhân gốc, sửa, viết test regression, ghi nhật ký.
5. **Kết thúc:** cập nhật `docx/knowledge/`, sơ đồ `docx/archify/`, `docx/README.md`, `docx/handoff.md`. Chỉ báo xong khi đủ Definition of Done trong `AGENTS.md`.

## 4. Lưu ý cho người sau

- **Chỉ sửa rule/skill trong `.agents/`.** `.claude/skills` và `.codex/skills` là junction nên tự cập nhật theo.
- Junction không lưu vào git được. Clone repo về máy mới thì chạy lại:
  ```powershell
  cmd /c mklink /J .claude\skills .agents\skills
  cmd /c mklink /J .codex\skills .agents\skills
  ```
  Hoặc copy thủ công nếu máy/CI không hỗ trợ junction.
- Antigravity chỉ tự đọc `.agents/` (hoặc `.agent/`) và `AGENTS.md`/`GEMINI.md`. **Không đổi tên `.agents/`.**
- Codex chưa được kiểm chứng việc tự đọc skill trong `.codex/skills`. `AGENTS.md` có bảng skill kèm đường dẫn nên agent vẫn mở được bằng tay.
- `archify/` là code bên thứ 3 (Apache-2.0), khoảng 25MB. Cập nhật bằng cách thay cả folder, rồi chạy `node .agents/skills/archify/bin/archify.mjs doctor`.
- FE (`frontend/`) và BE (`backend/`) nằm chung repo này và dùng chung một bộ rule/skill.
