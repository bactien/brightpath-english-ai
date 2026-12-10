# BrightPath English AI — Phần mềm Học Tiếng Anh K-12 Bằng AI

Ứng dụng Desktop đa cấp dành cho học sinh Việt Nam từ **Cấp 1 (Lớp 1–5)**, **Cấp 2 (Lớp 6–9)** đến **Cấp 3 (Lớp 10–12)**, được xây dựng trên kiến trúc **Tauri v2 (Rust + React/TypeScript + Tailwind CSS + SQLite)** và hỗ trợ **Hybrid AI** (Offline Curriculum, Google Gemini, OpenAI/Compatible, Ollama Local).

## Liên kết phát hành chính thức

- **Website giới thiệu & tải phần mềm (Vercel):** https://brightpath-english-ai.vercel.app
- **Phiên bản Mobile Web / PWA (chạy & cài đặt trên iPhone / Android):** https://brightpath-english-ai.vercel.app/app/
- **Mã nguồn GitHub:** https://github.com/bactien/brightpath-english-ai
- **Trang tải bản phát hành (GitHub Releases v2.0.0):** https://github.com/bactien/brightpath-english-ai/releases/tag/v2.0.0
  - Bộ cài đặt Windows (NSIS): `BrightPath-English-AI-2.0.0-Windows-Setup.exe`
  - Bản Portable không cần cài: `BrightPath-English-AI-2.0.0-Windows-Portable.zip`
  - Kiểm tra toàn vẹn: `SHA256SUMS.txt`

## Tài liệu Kỹ thuật & Vận hành (`docs/`)

- [Kiến trúc Hệ thống (`docs/ARCHITECTURE.md`)](./docs/ARCHITECTURE.md) — Tauri v2, Embedded JSON (`src-tauri/data/*.json`), SQLite 14 bảng + 6 chỉ mục, Dual-Engine TTS & PWA Proxy.
- [Ma trận Chương trình Lớp 1–9 & K-12 (`docs/CURRICULUM_MATRIX.md`)](./docs/CURRICULUM_MATRIX.md) — 198 bài học, 46 chuyên đề Ngữ pháp (319 câu), 135 thẻ từ Lớp 1–9, 12 đề Benchmark & phân bổ giọng bản xứ.
- [Bảo mật & Kiểm thử Chất lượng (`docs/SECURITY_AND_QA.md`)](./docs/SECURITY_AND_QA.md) — PIN SHA-256 salted, strict CSP, bộ lọc trẻ em K-12, 50 Rust tests, Vitest & GitHub Actions CI.
- [Triển khai Mobile PWA & Android APK (`docs/MOBILE_ANDROID_BUILD.md`)](./docs/MOBILE_ANDROID_BUILD.md) — Dùng ngay PWA tại `/app/` và hướng dẫn đóng gói `.apk`.
- [Nhật ký Phát hành `v2.0.0` (`docs/RELEASE_NOTES_v2.0.0.md`)](./docs/RELEASE_NOTES_v2.0.0.md).

## Tính năng chính

1. **Chương trình Toàn diện Lớp 1 → Lớp 9 (Cơ bản → Vận dụng → Nâng cao) & Kiến trúc `v2.0.0`:**
   - **198 bài học tích hợp sẵn (`54` bài chuyên sâu từng khối Lớp 1–9 + `144` bài chuẩn K-12):** Mỗi khối lớp từ **Lớp 1 → Lớp 9** đều phủ đủ 3 tầng *Cơ bản (nền tảng SGK) → Vận dụng (giao tiếp & viết đoạn) → Nâng cao (Cambridge Starters/Movers/Flyers, Chuyển cấp 5→6, HSG THCS & Đề vào 10)* kèm bộ lọc **Lớp (L1–L9)** & **Mức độ** tự chọn bài chuẩn trên cả 5 kỹ năng và Từ vựng SRS.
   - **Lộ trình Học Lớp 1–9 theo 3 Chặng & 12 Đề Benchmark:** Chuyển đổi linh hoạt giữa *Lộ trình Khối Lớp 1–9* và *6 Chặng Cấp học*, tích hợp **9 đề Kiểm tra Năng lực chuyên biệt Lớp 1–9** (`bench-g1` → `bench-g9`, 8 câu/đề) + 3 đề theo Cấp.
   - **Ngân hàng Từ vựng SRS theo từng Lớp (`15` từ/lớp × 9 lớp = `135` từ):** Tự động nạp theo lớp của hồ sơ khi tạo mới và có nút **Nạp bộ từ Lớp X** ngay trong Sổ tay SRS.
   - **Hội thoại Đa Giọng Bản Xứ (`speakNativeDialogue` & `select_dialogue_voice`):** Bài nghe & bài đọc từng khối lớp luân phiên giọng bản xứ Mỹ / Anh / Úc (`en-US`, `en-GB`, `en-AU`) theo nhân vật, kèm cầu nối `/api/tts` trên Mobile PWA và nút **Nạp sẵn Audio Bản xứ** vào cache 2 lớp để phát tức thì `0ms`.
   - **Hiệu năng & Bảo mật Chuẩn Sản phẩm:** Dữ liệu học liệu nhúng dạng JSON (`src-tauri/data/*.json` + `OnceLock`), `React.lazy` code-splitting + dynamic `webSeedData.json`, **6 chỉ mục SQLite**, mã PIN phụ huynh băm **SHA-256 + salt**, **CSP nghiêm ngặt**, **Mã đồng bộ nhanh `BP2:...` (Sync Code)** giữa Desktop ↔ Mobile, và tự động kiểm thử CI trên GitHub Actions.
2. **Học & Ôn Thi Ngữ pháp Tiếng Anh Lớp 1 → Lớp 9 (`GrammarLabView`):**
   - **46 chuyên đề & bộ đề tổng hợp chuẩn GDPT 2018 (319 bài tập):** Bao phủ đầy đủ từ **Lớp 1 → Lớp 5 (Tiểu học)** đến **Lớp 6 → Lớp 9 (THCS)**, kèm **Bộ đề Ôn thi Chuyển cấp Lớp 5 → Lớp 6 (12 câu)** và **Bộ đề Thi thử vào Lớp 10 chuẩn cấu trúc Sở GD&ĐT (15 câu)**.
   - **3 Tab học tập trực quan:** *Lý thuyết & Công thức Nhớ nhanh* (có dấu hiệu nhận biết, cảnh báo bẫy học sinh Việt Nam hay mắc & ví dụ đọc giọng Bản xứ / Song ngữ), *Luyện tập 4 dạng bài* (Trắc nghiệm, Điền từ chấp nhận viết tắt `don't`/`do not`, Tìm lỗi sai, Viết lại/Sắp xếp câu chạm thẻ từ), và *Thi Thử Đếm Ngược* chấm thang 10 & 100 điểm.
   - **Hỗ trợ AI & Sổ tay Lỗi:** Nút **Hỏi AI giải thích cặn kẽ**, **Tạo 5 câu luyện thêm theo chủ điểm yếu** (kiểm duyệt an toàn `safety.rs`) và lưu 1 chạm vào `mistake_notes` & SRS; lưu lịch sử trong bảng `grammar_attempts` (SQLite + `webStorageAdapter` + JSON backup).
2. **Động cơ Giọng đọc Kép Siêu nhanh (`Dual-Engine TTS` & `2-Layer Cache`):**
   - **Bộ Giọng Tiếng Anh Bản Xứ Neural (12+ giọng Mỹ / Anh / Úc, 0đ API Key):** Tích hợp trực tiếp Microsoft Edge Read Aloud Neural TTS (`en-US-AnaNeural`, `Aria`, `AvaMultilingual`, `AndrewMultilingual`, `en-GB-MaisieNeural`, `Sonia`, `Ryan`, `en-AU-NatashaNeural`...) tự động chọn thông minh theo giọng & cấp lớp.
   - **Quản lý Vòng đời VieNeu-TTS 48kHz Tự động:** Tự phát hiện thư mục `VieNeu-TTS`, tự khởi chạy nền (`CREATE_NO_WINDOW`) & nạp sẵn model ONNX khi mở app và tự động tắt tiến trình sạch sẽ khi thoát ứng dụng.
   - **Tăng tốc TTS Toàn diện (0ms chuyển `0.75x`):** Bộ nhớ đệm 2 lớp **RAM LRU + Disk Cache (`AppData/tts_cache/`, giới hạn 150 MB)** kết hợp **Lookahead Prefetch Song ngữ** ở `audio.ts` (vừa phát câu tiếng Việt vừa tải trước câu tiếng Anh) và giữ cao độ tự nhiên (`preservesPitch = true`).
2. **Gia sư Tiếng Anh Giọng nói 1-kèm-1 Dẫn dắt theo Lộ trình (`GuidedTutorView`):**
   - **2 Chế độ Giọng Hướng dẫn (Voice Instruction Mode):** Tùy chọn tức thì **100% Tiếng Anh** hoặc **Song ngữ Thông minh Anh–Việt** (tự tách đoạn: phần hướng dẫn tiếng Việt đọc bằng giọng Tiếng Việt qua `VieNeu-TTS` / `vi-VN`, phần câu/từ tiếng Anh tự chuyển sang giọng Tiếng Anh chuẩn; tự lọc ký hiệu IPA và hỗ trợ ngắt lời Barge-in tức thì).
   - **Tự chia Lộ trình 4 Chặng Vi mô (Micro-Roadmap):** Khởi động & Câu mẫu → Nói theo từng từ → Hội thoại dẫn dắt → Nâng cấp Bản xứ & Tổng kết (có sẵn **15 lộ trình mẫu** cho Cấp 1–2–3, nút **Tự chọn theo điểm yếu**, và tạo **Chủ đề tự chọn** có kiểm duyệt an toàn K-12).
   - **Nghe từng câu từng chữ & Vòng lặp "Sửa như Người Bản Xứ":** Hỗ trợ Push-to-Talk (`Space`), chế độ Rảnh tay VAD, ngắt lời Barge-in, Gemini Multimodal Audio / Whisper STT / bộ phân tích ngữ âm Offline; trả về **Thẻ Phản hồi 4 Tầng** (chấm màu từng từ + IPA, mẹo chỉnh âm cuối, sửa ngữ pháp `correctedEn`, nâng cấp bản xứ `nativeUpgradeEn` + giải thích vì sao người bản xứ nói vậy, cùng nút **Nghe chậm 0.75x**, **Nói lại câu này ngay** và **Lưu Sổ tay Lỗi & SRS**).
   - Đồng bộ đầy đủ trên Windows Desktop (`SQLite` bảng `guided_tutor_sessions`) và Mobile Web / PWA (`/app/`).
2. **Mini-Games, Xưởng Mascot, Lộ trình 6 Chặng & Kho bài học K-12 (144 bài học tích hợp sẵn):**
   - **Kho Trò chơi Tương tác (`MiniGamesHub`):** *Ghép Cặp Từ – Nghĩa*, *Xếp Câu Thông Minh* (tap-to-order thân thiện chuột & cảm ứng) và *Phản Xạ Nghe 60 Giây* tích combo XP.
   - **Bản đồ Lộ trình học (`LearningPathView`):** Tổ chức tuần tự thành **6 Chặng/cấp** kèm **Thử thách Tốt nghiệp Chặng**, bạn đồng hành **Mascot Companion** kèm **Xưởng Phụ kiện mở khóa bằng XP/Streak**, **3 Nhiệm vụ Hàng ngày**, **10 Huy hiệu Thành tích**, cỡ chữ tùy chỉnh (Nhỏ/Vừa/Lớn) và SFX phản hồi.
   - **Theo dõi & Đánh giá Năng lực Chuyên sâu (`CompetencyReportView`):** 3 Đề Kiểm tra Năng lực Tổng hợp (10 câu/đề, kèm câu nghe audio), **Biểu đồ Radar 6 trục**, **Biểu đồ Đường Xu hướng Tiến bộ theo thời gian (`competency_snapshots`)**, **Sổ tay Lỗi → SRS (`mistake_notes`)**, chẩn đoán đặc thù học sinh Việt Nam, kế hoạch 7 ngày tới và xuất **Báo cáo Phụ huynh (.html / In PDF)**.
   - Bài kiểm tra xếp lớp nhanh **15 câu** (5 câu/cấp) xác định trình độ CEFR cùng **24 thẻ từ vựng SRS cốt lõi mỗi cấp**.
   - Mỗi cấp học đều có sẵn **10 bài Nghe**, **10 bài Nói/Phonics**, **10 bài Đọc**, **9 bài Viết** và **9 kịch bản Giao tiếp Roleplay** (tổng **144 bài học**).
2. **Đa nền tảng: Desktop Windows + Mobile PWA + Sẵn sàng Tauri v2 Mobile (Android):**
   - Giao diện Mobile-First tự thích ứng: Bottom Navigation Bar + Drawer trượt cho màn hình nhỏ (`< 768px`), vùng an toàn `safe-area-inset` và có thể cài đặt lên màn hình chính (PWA) tại `/app/`.
   - **Sao lưu & Đồng bộ Tiến độ (JSON):** Xuất/Nhập hồ sơ học tập (XP, thẻ SRS, lịch sử bài làm, bài viết) bằng tệp `.json` giữa máy tính Windows và điện thoại mà không cần server đám mây.
2. **Động cơ Giọng đọc VieNeu-TTS 48kHz (TTS Studio tách biệt với LLM):**
   - Hỗ trợ chọn độc lập động cơ giọng đọc: **VieNeu-TTS Local (`http://localhost:8000/v1`)**, **VieNeu Cloud (`api.vieneu.io`)**, **OpenAI Neural TTS** hoặc **Windows Web Speech API**.
   - Cung cấp **25 giọng preset Bắc – Trung – Nam** (chọn riêng giọng Tiếng Việt giải thích và giọng Tiếng Anh/Song ngữ), nút khởi động server cục bộ, kiểm tra kết nối, nghe thử và nút loa **Nghe dịch / Nghe giải thích tiếng Việt** trong các phân hệ học (hỗ trợ cue `[cười]` nhẹ nhàng cho bé Cấp 1).
3. **5 Kỹ năng học tập tích hợp AI:**
   - **Nghe (Listening Lab):** Chọn giọng Anh-Mỹ (`en-US`) / Anh-Anh (`en-GB`), điều chỉnh tốc độ `0.75x / 1.0x / 1.25x`, bài tập trắc nghiệm, điền từ và nghe chép chính tả (*Dictation*).
   - **Nói & Phát âm (Speaking & Shadowing Studio):** Thu âm trực tiếp qua micro với sóng âm thời gian thực (WAV PCM 16kHz), phát lại giọng đọc để đối chiếu mẫu *Shadowing*, phân tích phát âm (Gemini Multimodal Audio, OpenAI Whisper STT và bộ phân tích ngữ âm Offline chỉ ra lỗi thiếu âm cuối, trọng âm, đuôi `-ed` của học sinh Việt Nam).
   - **Đọc hiểu tương tác (Reading Room):** Bấm vào bất kỳ từ nào trong đoạn văn để nghe phát âm, tra nghĩa ngữ cảnh tiếng Việt và lưu ngay vào sổ tay SRS; hỗ trợ nhờ AI tạo bài đọc mới theo chủ đề.
   - **Viết (Writing Coach):** Chấm bài theo 4 tiêu chí (*Task Response, Coherence, Vocabulary, Grammar*), chỉ lỗi trực quan kèm giải thích tiếng Việt, gợi ý viết lại tự nhiên hơn và nâng cấp từ vựng.
   - **Giao tiếp Giọng nói & Nhập vai AI (Conversational Roleplay):**
     - **15 kịch bản chuẩn** (5 kịch bản cho mỗi cấp học) kèm **Checklist 3 nhiệm vụ giao tiếp** và tính năng **Tạo tình huống mới** (có kiểm duyệt an toàn trẻ em).
     - **Giao tiếp giọng nói 2 chiều:** Ghi âm WAV 16kHz ngay trong khung chat, nhấn giữ phím **`Space`** (*Push-to-Talk*), chế độ **Rảnh tay (Hands-free VAD)** tự động nhận diện khoảng lặng 1.3s để gửi và tự bật mic lại sau khi AI trả lời (hỗ trợ ngắt lời AI *Barge-in*), nghe lại giọng mình và nút nghe chậm **`0.75x`** trên mọi câu AI.
     - **Sửa lỗi & Liên kết SRS:** Chỉnh ngữ pháp (`correctedEn`), gợi ý diễn đạt tự nhiên (`nativeUpgradeEn`), góp ý phát âm, bấm vào từng từ trong lời thoại AI để tra nghĩa/lưu SRS và **Phiếu Tổng kết buổi nói** cuối phiên.
     - **Động cơ Offline đa lượt:** Máy trạng thái hội thoại theo từng kịch bản giúp giao tiếp tự nhiên nhiều lượt ngay cả khi chưa nhập API Key.
3. **Sổ tay Từ vựng SRS 3 chế độ (SM-2):** Ôn theo *Lật thẻ*, *Nghe – Chọn nghĩa nhanh*, và *Nghe – Gõ từ*, kèm nút nghe phát âm song ngữ lưu cục bộ trong SQLite (Desktop) hoặc `localStorage` (Mobile PWA).
4. **Bảng điều khiển Phụ huynh & Bảo mật PIN:** Thống kê XP, chuỗi ngày học, điểm trung bình từng kỹ năng; bảo vệ khu vực cài đặt & API Key bằng mã PIN phụ huynh.

## Cấu trúc thư mục

- `src/`: Giao diện Desktop React + TypeScript + Tailwind CSS v4.
  - `src/components/`: Các phân hệ học tập (`DashboardView`, `PlacementTestView`, `ListeningLab`, `SpeakingStudio`, `ReadingRoom`, `WritingCoach`, `RoleplayChat`, `VocabSrsView`, `SettingsParentView`).
  - `src/services/`: Giao tiếp Tauri IPC (`api.ts`) và động cơ âm thanh Web Audio WAV 16kHz / VAD / TTS (`audio.ts`).
- `src-tauri/`: Core backend Rust & Tauri v2.
  - `src/db.rs`, `src/seed.rs`: SQLite schema, tự động migration, CRUD và giáo trình mẫu Cấp 1–2–3.
  - `src/roleplay_offline.rs`: Máy trạng thái hội thoại Offline đa lượt, phân tích sửa lỗi câu và tổng kết phiên.
  - `src/srs.rs`, `src/safety.rs`, `src/phonetics.rs`: Thuật toán SM-2, bộ lọc an toàn trẻ em K-12, phân tích phát âm/viết Offline.
  - `src/ai/`: Lớp trừu tượng `AiService` cho Gemini (Text + Multimodal Audio), OpenAI (Chat + Whisper STT + Neural TTS), Ollama, VieNeu-TTS 48kHz (`vieneu.rs`) và Offline fallback.
- `website/`: Website giới thiệu sản phẩm & cổng tải bộ cài đặt (React + Vite + Tailwind CSS v4 + `vercel.json`) deploy trên Vercel.

## Cấu hình AI & VieNeu-TTS trong phần mềm

Sau khi mở ứng dụng, vào mục **Phụ huynh & Cài đặt**:
- **Offline Curriculum:** Dùng ngay hoàn toàn miễn phí với **198 bài học mẫu** (gồm 54 bài chuyên sâu Lớp 1–9), **46 chuyên đề Ngữ pháp (319 câu)**, **12 đề Đánh giá Năng lực**, 3 Mini-Games, lộ trình 3 tầng theo lớp & 6 chặng, giọng bản xứ Neural / Web Speech TTS và bộ phân tích phát âm/viết/hội thoại đa lượt cục bộ.
- **VieNeu-TTS 48kHz (`D:\VieNeu-TTS`):** Clone repo `https://github.com/pnnbao97/VieNeu-TTS.git`, cài bằng `uv sync` (chế độ CPU ONNX Runtime, trỏ `HF_HOME`/`UV_CACHE_DIR` sang ổ `D:` nếu cần tiết kiệm ổ `C:`), chạy `uv run python -m apps.openai_speech --port 8000` (hoặc bấm nút **Khởi động VieNeu-TTS Server** ngay trong phần TTS Studio của Settings) để sử dụng 25 giọng đọc Bắc–Trung–Nam & song ngữ 48kHz.
- **Google Gemini:** Chọn nhà cung cấp `Google Gemini`, dán API Key (ví dụ model `gemini-2.5-flash`) để mở khóa hội thoại giọng nói multimodal (nghe audio WAV trực tiếp), chấm luận và tạo kịch bản/bài đọc tự do.
- **OpenAI / Compatible:** Hỗ trợ OpenAI (GPT + Whisper STT + Neural TTS MP3 phân vai) hoặc các endpoint tương thích OpenAI.
- **Ollama Local:** Kết nối tới Ollama chạy nội bộ (mặc định `http://localhost:11434`).

## Kiểm thử, Phát triển & Đóng gói

### Chạy kiểm thử (Tests)
```powershell
# Kiểm thử Frontend (Vitest)
npm test

# Kiểm thử Backend Rust (Unit & Integration tests)
cd src-tauri
cargo test
```

### Chạy chế độ phát triển (Dev)
```powershell
npm run tauri dev
```

### Đóng gói phát hành (Release & Installer)
```powershell
npm run tauri build
```
Sau khi build xong:
- File chạy trực tiếp (kèm `WebView2Loader.dll` cùng thư mục):
  `src-tauri\target\release\brightpath-english-ai.exe`
- Bộ cài đặt Windows (NSIS Setup):
  `src-tauri\target\release\bundle\nsis\BrightPath English AI_1.8.0_x64-setup.exe`

### Build phiên bản Mobile PWA & Hướng dẫn build Android APK (Tauri v2)
```powershell
# Đóng gói bản Mobile PWA vào website/public/app/
npm run build:pwa

# Nếu máy đã cài Android SDK/NDK và Rust Android target:
# Lưu ý: đổi crate-type trong src-tauri/Cargo.toml thành ["staticlib", "cdylib", "rlib"] trước khi build Android
rustup target add aarch64-linux-android armv7-linux-androideabi
npm run tauri android init
npm run tauri android build -- --apk
```

### Build & Deploy Website (`website/`)
```powershell
cd website
npm install
npm run build
vercel deploy --prod
```
