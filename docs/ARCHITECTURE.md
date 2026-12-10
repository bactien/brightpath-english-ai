# BrightPath English AI v2.0.0 — Kiến trúc Hệ thống (System Architecture)

Tài liệu này mô tả chi tiết kiến trúc kỹ thuật của **BrightPath English AI v2.0.0** — nền tảng học tiếng Anh K-12 offline-first chạy đồng bộ trên **Windows Desktop (Tauri v2 + Rust + SQLite)** và **Mobile Web / PWA (`/app/`)**.

---

## 1. Tổng quan Kiến trúc Đa nền tảng

```mermaid
flowchart TB
    subgraph UI["Frontend React 19 + TypeScript + Tailwind CSS v4 (React.lazy Split)"]
        App["App.tsx + Sidebar (Desktop & Mobile Bottom Nav)"]
        Views["13 Phân hệ Học tập & Quản trị (Lazy Chunks)"]
        Audio["audio.ts (WavMicRecorder + VAD + Bilingual Queue + Multi-Speaker Dialogue)"]
        Api["api.ts (Runtime Bridge)"]
    end

    subgraph Desktop["Desktop Runtime (Tauri v2 + Rust)"]
        Cmd["commands.rs (40+ IPC Commands)"]
        Db["db.rs (SQLite 14 Tables + 6 Secondary Indexes + SHA-256 PIN)"]
        Data["src-tauri/data/*.json (include_str! + OnceLock)"]
        Ai["ai/mod.rs (Gemini / OpenAI / Ollama / Offline Fallback)"]
        Tts["Dual-Engine TTS (Edge Neural 14 Voices + VieNeu-TTS 48kHz + 2-Tier Cache)"]
        Safe["safety.rs (K-12 Child Safety Guardrails)"]
    end

    subgraph PWA["Mobile Web / PWA Runtime (Vercel /app/)"]
        WebAdapter["webStorageAdapter.ts (localStorage + Dynamic webSeedData.json)"]
        Proxy["Vercel Serverless /api/tts (Edge Neural Proxy -> WebSpeech Fallback)"]
    end

    App --> Views --> Api
    Views --> Audio
    Api -- "isTauriDesktop() == true" --> Cmd
    Api -- "Browser / Mobile PWA" --> WebAdapter
    Cmd --> Db
    Cmd --> Ai
    Cmd --> Tts
    Cmd --> Safe
    Db --> Data
    WebAdapter --> Proxy
```

---

## 2. Kiến trúc Dữ liệu Tĩnh Nhúng (Embedded JSON Data Architecture)

Từ phiên bản `v2.0.0`, toàn bộ học liệu K-12 (~700 KB) được chuẩn hóa thành 7 tệp JSON có cấu trúc tại `src-tauri/data/` và biên dịch trực tiếp vào binary Rust bằng `include_str!` + `std::sync::OnceLock`:

| Tệp dữ liệu (`src-tauri/data/`) | Module tải | Quy mô dữ liệu |
|---|---|---|
| `lessons.json` | `seed.rs` + `curriculum/mod.rs` | **198 bài học** (78 Cấp 1, 72 Cấp 2, 48 Cấp 3; trong đó 54 bài chuẩn hóa theo Lớp 1–9 & 3 tầng độ khó) |
| `grade_vocab_packs.json` | `curriculum/mod.rs` | **135 thẻ từ vựng chuyên biệt Lớp 1–9** (15 từ/lớp × 3 tầng Basic/Intermediate/Advanced) |
| `starter_vocab.json` | `seed.rs` | **72 thẻ từ vựng khởi động** (24 thẻ/cấp) |
| `grammar_topics.json` | `grammar/mod.rs` | **46 chuyên đề & đề thi Ngữ pháp Lớp 1–9** (**319 câu hỏi** 4 dạng bài) |
| `benchmarks.json` | `seed.rs` | **12 đề Kiểm tra Đánh giá Năng lực** (3 đề theo Cấp + **9 đề chuẩn theo từng Lớp 1–9**, mỗi đề 8 câu) |
| `guided_tutor_tracks.json` | `guided_tutor.rs` | **15 lộ trình Gia sư Giọng nói 1-kèm-1** (5 lộ trình/cấp × 4 chặng vi mô) |
| `placement_questions.json` | `seed.rs` | **15 câu hỏi Kiểm tra Xếp lớp** (5 câu/cấp) |

**Lợi ích kỹ thuật:**
- Cắt giảm mạnh thời gian biên dịch Rust (`cargo test` và `tauri build`) trên Windows MinGW vì loại bỏ hơn 430 KB AST macro `serde_json::json!`.
- Không phụ thuộc đường dẫn tệp rời khi cài đặt `.exe` hay chạy bản Portable `.zip`.
- Đồng bộ 100% sang Mobile PWA thông qua công cụ `cargo run --example dump_seed` xuất ra `src/services/webSeedData.json` (tải bất đồng bộ qua `await import(...)` — không làm phình bundle khởi động Desktop).

---

## 3. Kiến trúc Cơ sở Dữ liệu SQLite (`src-tauri/src/db.rs`)

### 3.1 Danh sách 14 bảng dữ liệu
1. `profiles` — Hồ sơ học sinh (lớp, cấp học, CEFR, XP, chuỗi ngày học Streak, mục tiêu ngày).
2. `settings` — Cấu hình AI & TTS (API Key chỉ lưu tại SQLite cục bộ, mã PIN phụ huynh băm `sha256:v1:<salt>:<hex>`).
3. `lessons` — Kho bài học tích hợp & bài tự tạo (gồm các cột mở rộng `grade`, `difficulty_tier`, `unit_tag`, `voice_preset` có migration tự động).
4. `vocab_cards` — Sổ tay từ vựng SRS theo thuật toán **SM-2** (gồm `grade`, `difficulty_tier`, `unit_tag`).
5. `activity_logs` — Nhật ký mọi hoạt động học tập, điểm số, XP và thời lượng.
6. `chat_messages` — Lịch sử hội thoại Roleplay AI kèm phản hồi sửa ngữ pháp/nâng cấp bản xứ.
7. `writing_submissions` — Bài viết học sinh và phiếu chấm rubric AI.
8. `placement_questions` — Ngân hàng 15 câu kiểm tra xếp lớp.
9. `assessment_attempts` — Lịch sử các bài Kiểm tra Đánh giá Năng lực định kỳ.
10. `mistake_notes` — Sổ tay Lỗi cần lưu ý (tự động gom từ Nói/Viết/Giao tiếp/Ngữ pháp để luyện bù hoặc đưa vào SRS).
11. `competency_snapshots` — Mốc năng lực 6 trục theo thời gian (vẽ biểu đồ xu hướng tiến bộ).
12. `mascot_cosmetics` — Trạng thái mở khóa & trang bị phụ kiện cho linh vật đồng hành.
13. `guided_tutor_sessions` — Phiên học Gia sư Giọng nói 1-kèm-1 và lịch sử phản hồi 4 tầng.
14. `grammar_attempts` — Lịch sử làm chuyên đề & đề ôn thi Ngữ pháp Lớp 1–9.

### 3.2 Chỉ mục thứ cấp tối ưu truy vấn (6 Secondary Indexes)
- `idx_activity_logs_profile_date (profile_id, created_at DESC)` — Tăng tốc biểu đồ 14 ngày, Streak và tổng hợp báo cáo năng lực.
- `idx_vocab_cards_profile_due (profile_id, due_at)` — Tăng tốc lọc thẻ từ vựng SRS đến hạn ôn.
- `idx_chat_messages_profile_scenario (profile_id, scenario_id, created_at)` — Tăng tốc tải lịch sử hội thoại Roleplay.
- `idx_grammar_attempts_profile_topic (profile_id, topic_id, created_at DESC)` — Tăng tốc tính điểm cao nhất theo từng chuyên đề ngữ pháp.
- `idx_lessons_grade_skill_tier (grade, skill, difficulty_tier)` — Tăng tốc bộ lọc Khối lớp 1–9 × Tầng độ khó.
- `idx_mistake_notes_profile_resolved (profile_id, resolved, created_at DESC)` — Tăng tốc Sổ tay Lỗi chưa khắc phục.

---

## 4. Kiến trúc Giọng đọc Kép & Đa Giọng Bản Xứ (Dual-Engine TTS)

1. **Định tuyến Song ngữ Độc lập (`src-tauri/src/ai/mod.rs`):**
   - **Tiếng Anh (`lang == "en"`):** Ưu tiên `Edge Neural Native` (12 giọng Anh-Mỹ / Anh-Anh / Anh-Úc, 0đ API Key, hỗ trợ `voice_preset` từng bài và phân vai hội thoại đa người nói `select_dialogue_voice`) → dự phòng OpenAI Neural TTS → VieNeu → Web Speech API.
   - **Tiếng Việt (`lang == "vi"`):** Ưu tiên `VieNeu-TTS 48kHz` Local/Cloud (25 giọng Bắc/Trung/Nam, tự khởi chạy nền không hiện cửa sổ CMD đen, auto-warmup và tự tắt sạch khi đóng app) → dự phòng `Edge Neural vi-VN` (`HoaiMyNeural` / `NamMinhNeural`) → Web Speech `vi-VN`.
2. **Tăng tốc 2 Lớp + Đổi tốc độ 0ms (`src-tauri/src/ai/tts_cache.rs`):**
   - **Lớp 1 (RAM LRU — 64 mục):** Phát lại trong phiên mất `< 2ms`.
   - **Lớp 2 (Disk Cache — tối đa 150 MB tại `AppData/tts_cache/`):** Khóa hash ổn định `(engine, voice, lang, normalized_text)`.
   - Luôn sinh và lưu cache ở tốc độ `1.0x`; khi bấm nghe chậm `0.75x` hoặc nhanh `1.25x`, trình phát đổi `audio.playbackRate` kèm `preservesPitch = true` trong **0ms** không cần gọi lại mạng.
3. **Phát Hội thoại Đa Giọng & Prefetch Song ngữ (`src/services/audio.ts`):**
   - `parseNativeDialogueLines` + `speakNativeDialogue`: Tự tách dòng `Speaker: text` và gán giọng bản xứ riêng cho từng nhân vật (VD: *Teacher* giọng `en-GB-SoniaNeural`, *Student* giọng `en-US-AnaNeural`) kèm nạp trước đoạn kế tiếp (`lookahead prefetch`).
   - `splitBilingualSegments` + `speakBilingualSequence`: Tự tách câu hỗn hợp Việt–Anh, dùng giọng Việt cho lời giảng và giọng Anh bản xứ cho câu mẫu.
4. **Cầu nối Giọng Bản Xứ cho Mobile PWA (`website/api/tts.js`):**
   - Endpoint Serverless `/api/tts` trên Vercel xác thực danh sách trắng 14 giọng Neural, giới hạn 450 ký tự, trả về MP3 kèm HTTP cache `86400s` và tự dự phòng mượt về Web Speech API khi offline.

---

## 5. Tối ưu Hiệu năng Frontend & Đồng bộ Đa thiết bị

- **Code Splitting (`src/App.tsx`):** Toàn bộ 13 phân hệ học tập phụ được nạp theo nhu cầu qua `React.lazy` + `Suspense`, giúp tách nhỏ gói JavaScript khởi động chính.
- **Dynamic Seed Chunk (`src/services/webStorageAdapter.ts`):** Tệp `webSeedData.json` chỉ được tải qua `await import("./webSeedData.json")` khi chạy trên trình duyệt/Mobile PWA — Desktop Tauri không phải tải hay parse tệp này.
- **Đồng bộ Không Cần Server (Zero-Server Sync):** Hỗ trợ cả xuất/nhập tệp `.json` và **Mã đồng bộ nhanh `BP2:...` (UTF-8 Base64 Sync Code)** để phụ huynh sao chép qua Zalo/Ghi chú giữa Windows Desktop và Mobile PWA.

