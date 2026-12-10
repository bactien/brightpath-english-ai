# Hướng dẫn Triển khai Phiên bản Mobile (PWA & Tauri v2 Android APK)

BrightPath English AI v2.0.0 hỗ trợ 2 phương thức sử dụng trên điện thoại di động:
1. **Mobile Web / PWA (Sẵn sàng ngay trên cả iPhone iOS & Android):** Truy cập trực tiếp `https://brightpath-english-ai.vercel.app/app/` → chọn **Thêm vào màn hình chính (Add to Home Screen)** để dùng như ứng dụng độc lập, đầy đủ 198 bài học, 46 chuyên đề ngữ pháp Lớp 1–9, 12 đề Benchmark và đồng bộ tiến độ với Desktop qua Mã đồng bộ `BP2:...`.
2. **Native Android APK / AAB (Tauri v2 Mobile):** Hướng dẫn biên dịch dưới đây dành cho lập trình viên muốn xuất tệp `.apk` cài đặt trực tiếp trên Android.

---

## 1. Yêu cầu Môi trường Biên dịch Android (Khuyến nghị đặt trên ổ `D:\`)

1. **Java JDK 17 (Temurin / OpenJDK):**
   ```powershell
   $env:JAVA_HOME = "D:\android_toolchain\jdk-17"
   ```
2. **Android SDK & NDK (r26d hoặc r27):**
   Cài qua Android Studio hoặc `cmdline-tools` (`platform-tools`, `platforms;android-34`, `build-tools;34.0.0`, `ndk;26.3.11579264`):
   ```powershell
   $env:ANDROID_HOME = "D:\android_toolchain\sdk"
   $env:NDK_HOME = "D:\android_toolchain\sdk\ndk\26.3.11579264"
   ```
3. **Rust Android Targets:**
   ```powershell
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
   ```

---

## 2. Cấu hình `src-tauri/Cargo.toml` Khi Build Android

> [!IMPORTANT]
> Trên Windows MinGW (khi đóng gói bản Desktop `.exe`), `src-tauri/Cargo.toml` giữ `crate-type = ["rlib"]` để tránh giới hạn 65,535 COFF exports của linker MinGW.
> Khi biên dịch bản **Android**, hãy tạm đổi dòng `crate-type` trong `src-tauri/Cargo.toml` thành:
> ```toml
> [lib]
> name = "brightpath_english_ai_lib"
> crate-type = ["staticlib", "cdylib", "rlib"]
> ```

---

## 3. Các Lệnh Khởi tạo & Đóng gói `.apk`

```powershell
# 1. Khởi tạo thư mục dự án Android (chỉ cần chạy 1 lần)
npm run tauri android init

# 2. Chạy thử trên máy ảo hoặc điện thoại thật qua USB Debugging (adb devices)
npm run tauri android dev

# 3. Đóng gói file APK phát hành (arm64-v8a phổ biến trên 99% máy Android hiện đại)
npm run tauri android build -- --apk --target aarch64
```

Tệp APK đầu ra sẽ nằm tại:
`src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk` (hoặc thư mục `arm64/`).

---

## 4. Lưu ý Sẵn có trong Mã nguồn cho Mobile

- `src-tauri/src/lib.rs` đã có sẵn entry point `#[cfg_attr(mobile, tauri::mobile_entry_point)] pub fn run()`.
- Các tiến trình nền chỉ dành cho Windows (`VieNeu-TTS` sidecar local) đã được cô lập bằng `#[cfg(desktop)]` nên không gây lỗi biên dịch trên Android.
- Giao diện React (`Sidebar.tsx`, `index.html`, `index.css`) đã hỗ trợ sẵn `viewport-fit=cover`, vùng an toàn tai thỏ (`env(safe-area-inset-*)`), thanh điều hướng dưới (Bottom Nav) và mở khóa `AudioContext` ngay cú chạm đầu tiên (`unlockMobileAudio`).

