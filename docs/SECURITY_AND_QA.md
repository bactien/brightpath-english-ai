# Bảo mật, An toàn Trẻ em & Kiểm thử Chất lượng (Security & QA) — v2.0.0

---

## 1. Kiến trúc Bảo mật & Quyền riêng tư

### 1.1 Bảo vệ Dữ liệu & Khóa API (Desktop Tauri v2)
- **Offline-first SQLite:** Toàn bộ hồ sơ, lịch sử học, bài viết và thẻ SRS nằm cục bộ trong `APPDATA\vn.edtech.brightpath.english\brightpath_english.sqlite3` — không thu thập hay gửi dữ liệu học sinh lên máy chủ bên thứ ba.
- **Cách ly API Key tuyệt đối:** Khóa API (Google Gemini, OpenAI, VieNeu Cloud) chỉ lưu ở backend Rust (bảng `settings`) và **không bao giờ trả nguyên văn ra Frontend** (`AiSettingsPublic` chỉ trả chuỗi che `••••••XXXX`).
- **Băm Mã PIN Phụ huynh (`SHA-256 + 16-byte random salt`):**
  - Định dạng lưu trữ: `sha256:v1:<32-hex-salt>:<64-hex-digest>` (`hash_parent_pin` trong `src-tauri/src/db.rs`).
  - Tương thích ngược (`verify_parent_pin_hash`): Tự động xác thực mã PIN plaintext cũ của phiên bản `< 2.0.0` và nâng cấp sang hash mới ngay khi phụ huynh lưu lại cài đặt.
- **Content Security Policy (CSP) Nghiêm ngặt (`src-tauri/tauri.conf.json`):**
  - Không còn `"csp": null`. Chỉ cho phép `script-src 'self'`, `media-src 'self' data: blob:`, và `connect-src` giới hạn về `ipc:`, `localhost` (Ollama/VieNeu local) cùng các endpoint AI/TTS HTTPS hợp lệ.

### 1.2 An toàn Nội dung Trẻ em K-12 (`src-tauri/src/safety.rs`)
- Mọi nội dung học sinh/phụ huynh tự tạo (Kịch bản Roleplay tùy chỉnh, Chủ đề Gia sư 1-kèm-1 tùy chỉnh, Câu hỏi luyện Ngữ pháp AI) và mọi lượt hội thoại đều đi qua bộ lọc `check_child_safety` (chặn từ khóa độc hại, bạo lực, chất cấm, tự hại, nội dung 18+ với biên từ chính xác tránh nhận nhầm chuỗi con).
- Mọi system prompt gửi AI đều ép giọng điệu sư phạm, tích cực, khích lệ và phù hợp lứa tuổi K-12.

### 1.3 Lưu ý Riêng tư trên Mobile PWA (`/app/`)
- Trên phiên bản trình duyệt (`webStorageAdapter.ts`), dữ liệu học tập lưu tại `localStorage` của thiết bị.
- Khuyến nghị phụ huynh sử dụng chế độ **Offline Curriculum** (miễn phí, không cần nhập API Key trên trình duyệt công cộng) và sao lưu định kỳ bằng **Tệp JSON** hoặc **Mã đồng bộ `BP2:...`**.

---

## 2. Hệ thống Kiểm thử Tự động (Automated QA)

### 2.1 Backend Rust (`cargo test -- --nocapture`) — 51 Test Cases
Bao phủ toàn bộ logic lõi:
- **CSDL & Migration (`db::tests`):** Khởi tạo 14 bảng, nâng cấp an toàn từ CSDL `v1.7.0` cũ thiếu cột `grade` lên `v2.0.0` trước khi tạo **6 chỉ mục thứ cấp `idx_*`**, kiểm chứng băm & xác thực **SHA-256 Parent PIN** (cả hash mới & legacy plaintext), che API Key, round-trip xuất/nhập hồ sơ JSON, nâng cấp ngân hàng Placement 15 câu, xác minh cột `grade / difficulty_tier / unit_tag / voice_preset` trên toàn bộ bài học.
- **Chương trình & Ngữ pháp (`curriculum::tests`, `seed::tests`, `grammar::tests`):** Toàn vẹn 198 bài học, đủ 3 tầng & 5 kỹ năng cho Lớp 1–9, đủ 15 từ/lớp × 9 lớp = 135 thẻ từ vựng, đủ 46 chuyên đề Ngữ pháp & chuẩn hóa đáp án rút gọn (`don't` vs `do not`).
- **Giọng đọc & Bộ đệm (`ai::native_tts::tests`, `ai::vieneu::tests`, `ai::tts_cache::tests`):** 14 giọng Neural, 25 giọng VieNeu, `Sec-MS-GEC` 64 ký tự hex, `select_dialogue_voice`, `build_edge_ssml`, RAM + Disk LRU cache phục vụ đa tốc độ `0.75x/1.0x/1.25x`.
- **Gia sư & Hội thoại (`guided_tutor::tests`, `roleplay_offline::tests`, `phonetics::tests`, `safety::tests`, `srs::tests`):** 15 lộ trình Gia sư, phản hồi 4 tầng, chấm phát âm lỗi học sinh Việt (thiếu âm cuối `/s/, /ed/`), thuật toán SM-2 và bộ lọc an toàn K-12.

### 2.2 Frontend TypeScript (`npx tsc --noEmit` & `npm test` — Vitest)
- `src/services/audio.test.ts`: Bộ tách đoạn song ngữ `splitBilingualSegments`, phân tích hội thoại đa giọng `parseNativeDialogueLines`, kiểm tra `VoiceActivityDetector` & hủy hàng đợi Barge-in.
- `src/services/curriculum.test.ts`: Lọc bài học & thẻ từ theo Khối lớp 1–9 và Tầng độ khó (`basic / intermediate / advanced`).
- `src/services/learningPath.test.ts`: Mở khóa chặng tuần tự, `computeGradeLearningPath` 3 tầng Lớp 1–9, tạo câu hỏi Tốt nghiệp Chặng, và xuất báo cáo phụ huynh HTML (kiểm tra chống XSS HTML escaping).
- `src/services/guidedTutor.test.ts` & `src/services/sfx.test.ts`: Chế độ đọc song ngữ mặc định theo cấp học và hiệu ứng âm thanh.

### 2.3 Continuous Integration (`.github/workflows/ci.yml`)
Mọi lượt `push` hoặc `pull_request` lên nhánh `main` tự động chạy 2 job song song:
1. `frontend-and-website` (Ubuntu + Node 22): `tsc --noEmit` → `npm test` → `npm run build` → `npm run build:pwa` → `website` build.
2. `rust-backend` (Windows + Rust stable): `cargo test -- --nocapture`.

### 2.4 Danh mục Nghiệm thu Phát hành (Release Verification Checklist)
1. 100% `cargo test` và `vitest` pass, `tsc --noEmit` 0 lỗi.
2. `dump_seed` xuất `webSeedData.json` không chứa UTF-8 BOM, khớp đủ 198 bài học, 12 đề Benchmark, 46 chuyên đề Ngữ pháp, 135 thẻ từ Lớp 1–9.
3. Bundle khởi động chính `dist/assets/index-*.js` nhỏ gọn (đã tách `React.lazy` + dynamic `webSeedData.json`).
4. Build Windows Release (`BrightPath-English-AI-2.0.0-Windows-Setup.exe` & `Portable.zip`) + `SHA256SUMS.txt`.
5. Khởi chạy thực tế `brightpath-english-ai.exe`, kiểm tra tiến trình hoạt động ổn định và xác minh file SQLite thực tế chứa đủ 14 bảng + 6 chỉ mục `idx_*`.
6. Kiểm tra HTTP 200 cho website Vercel (`/`), Mobile PWA (`/app/`, `/app/manifest.webmanifest`) và 3 tệp tải trên GitHub Releases `v2.0.0`.

