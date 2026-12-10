# Release Notes — BrightPath English AI v2.0.0

**Ngày phát hành:** 10/12/2026  
**Phiên bản:** `v2.0.0` (Nâng cấp lớn từ `v1.7.0` / `v1.8.0-dev`)

---

## 1. Điểm nhấn Nâng cấp Chính (P0 → P3)

### 🎓 Chương trình Tiếng Anh Hoàn chỉnh Lớp 1 → Lớp 9 (Cơ bản → Nâng cao)
- **Mở rộng kho học liệu lên 198 bài học** (78 Cấp 1, 72 Cấp 2, 48 Cấp 3), bổ sung **54 bài chuyên sâu Lớp 1 → Lớp 9** phủ đủ 3 tầng độ khó (`Cơ bản → Trung cấp → Nâng cao`) và đủ 5 kỹ năng (*Nghe, Nói, Đọc, Viết, Giao tiếp*).
- **Bộ lọc Khối lớp & Tầng độ khó thông minh (`GradeTierFilter`):** Tự động chọn bài học đầu tiên phù hợp ngay khi chuyển Lớp hoặc Tầng ở cả 5 phân hệ kỹ năng — loại bỏ lỗi giao diện giữ nguyên bài cũ.
- **Lộ trình Học Lớp 1–9 theo 3 Chặng (`LearningPathView`):** Chuyển đổi linh hoạt giữa *Theo Khối Lớp 1–9 (Cơ bản → Vận dụng → Nâng cao)* và *6 Chặng Cấp học*, có nút nhảy nhanh sang Ngữ pháp Lớp X và Bộ từ SRS Lớp X.
- **135 Thẻ Từ vựng SRS Chuyên biệt Lớp 1–9:** Nạp nhanh 15 từ vựng phân tầng cho từng lớp chỉ bằng 1 bấm trong Sổ tay SRS (`seed_grade_vocab_to_profile`).
- **9 Đề Kiểm tra Đánh giá Năng lực Riêng cho Lớp 1 → Lớp 9 (`bench-g1` → `bench-g9`):** Nâng tổng ngân hàng đánh giá lên **12 bộ đề** (mỗi đề Lớp 1–9 gồm 8 câu chuẩn khung GDPT 2018).

### 🎙️ Giọng Tiếng Anh Bản Xứ Đa Nhân Vật & Tăng tốc Âm thanh
- **Hội thoại Đa Giọng Bản Xứ (`speakNativeDialogue`):** Tự động phân tách từng vai nhân vật trong bài Nghe & Đọc để phát bằng các giọng Neural Anh-Mỹ, Anh-Anh, Anh-Úc khác nhau kèm nạp trước đoạn kế tiếp.
- **Ưu tiên Giọng chuẩn theo từng bài (`voicePreset`):** Áp dụng đồng nhất trong `ListeningLab`, `SpeakingStudio` và `ReadingRoom`, kèm nút **Nạp sẵn âm thanh Lớp X** và tự động làm nóng nền sau khi mở ứng dụng.
- **Cầu nối Giọng Bản Xứ cho Mobile PWA (`/api/tts`):** Thêm Vercel Serverless TTS proxy với danh sách trắng 14 giọng Neural và dự phòng mượt về Web Speech API.

### ⚡ Kiến trúc, Hiệu năng & Bảo mật Chuẩn Sản phẩm
- **Kiến trúc Dữ liệu JSON Nhúng (`src-tauri/data/*.json`):** Chuyển toàn bộ 7 bộ dữ liệu sang tệp JSON nạp bằng `include_str!` + `OnceLock`, cắt giảm mạnh thời gian biên dịch Rust.
- **Code Splitting & Lazy Seed Loading:** Tách 13 màn hình bằng `React.lazy` + `Suspense` và nạp động `webSeedData.json` chỉ cho PWA — giảm mạnh dung lượng gói JS khởi động chính.
- **6 Chỉ mục SQLite Thứ cấp (`idx_*`):** Tối ưu tốc độ truy vấn nhật ký học, thẻ SRS đến hạn, lịch sử chat, bài ngữ pháp, bộ lọc bài học và sổ tay lỗi.
- **Bảo mật Nâng cao:** Băm mã PIN phụ huynh bằng `SHA-256 + random salt`, bật **Content Security Policy (CSP)** nghiêm ngặt trong `tauri.conf.json`, và bổ sung **Mã đồng bộ nhanh `BP2:...` (Sync Code Copy/Paste)** giữa Desktop ↔ Mobile.
- **Tự động hóa CI & Bộ Tài liệu Đầy đủ:** Thêm GitHub Actions workflow `.github/workflows/ci.yml` và đầy đủ 5 tài liệu kỹ thuật trong `docs/`.

---

## 2. Tài liệu Kỹ thuật đi kèm
- [Kiến trúc Hệ thống (`docs/ARCHITECTURE.md`)](./ARCHITECTURE.md)
- [Ma trận Chương trình Lớp 1–9 & K-12 (`docs/CURRICULUM_MATRIX.md`)](./CURRICULUM_MATRIX.md)
- [Bảo mật & Kiểm thử Chất lượng (`docs/SECURITY_AND_QA.md`)](./SECURITY_AND_QA.md)
- [Hướng dẫn Mobile PWA & Build Android APK (`docs/MOBILE_ANDROID_BUILD.md`)](./MOBILE_ANDROID_BUILD.md)

