import { useState } from "react";
import {
  Archive,
  Award,
  BookOpen,
  CheckCircle2,
  ChevronDown,
  Cpu,
  Download,
  ExternalLink,
  Headphones,
  HelpCircle,
  KeyRound,
  Lock,
  MessageCircle,
  Mic,
  PenTool,
  ShieldCheck,
  Smartphone,
  Sparkles,
  Volume2,
} from "lucide-react";
import {
  getChecksumUrl,
  getPortableDownloadUrl,
  getReleasesUrl,
  getRepoUrl,
  getSetupDownloadUrl,
  RELEASE_CONFIG,
} from "./config";

type LevelKey = "cap1" | "cap2" | "cap3";

const LEVEL_DATA: Record<
  LevelKey,
  {
    badge: string;
    title: string;
    cefr: string;
    speed: string;
    gradient: string;
    summary: string;
    highlights: string[];
    scenarios: string[];
    sampleStudent: string;
    sampleAi: string;
    sampleCorrection: string;
    sampleUpgrade: string;
  }
> = {
  cap1: {
    badge: "Cấp 1 • Lớp 1–5",
    title: "Khơi dậy niềm vui tiếng Anh tự nhiên",
    cefr: "Pre-A1 – A1",
    speed: "0.75x – 0.85x chậm rõ",
    gradient: "from-amber-400 via-orange-400 to-rose-400",
    summary:
      "Giao diện tươi sáng, chữ lớn, nhiều phần thưởng XP & huy hiệu. Gia sư AI giải thích tiếng Việt ân cần, luyện Phonics và câu giao tiếp gần gũi hằng ngày.",
    highlights: [
      "Phonics & phát âm chuẩn âm gió cuối (/s/, /z/, /t/)",
      "Chủ đề lớp học, thú cưng, đồ ăn, gia đình",
      "Gợi ý song ngữ có nút nghe mẫu trước khi nói",
      "Tốc độ nghe chậm rãi 0.75x giúp bé bắt kịp từng từ",
    ],
    scenarios: [
      "Mua kem ở tiệm bánh kẹo",
      "Làm quen bạn mới ở lớp",
      "Đưa thú cưng đi khám bác sĩ",
      "Gọi bữa trưa ở căng-tin",
      "Chọn áo mới đón Tết cùng Gấu Bông",
      "Làm quen bạn mới chuyển trường",
      "Chia sẻ & đổi đồ chơi vui vẻ",
    ],
    sampleStudent: "I very like chocolate ice cream!",
    sampleAi:
      "Yummy choice! Would you like your ice cream in a crunchy cone or a cute cup?",
    sampleCorrection: "I really like chocolate ice cream!",
    sampleUpgrade: "I'd love a scoop of chocolate ice cream, please!",
  },
  cap2: {
    badge: "Cấp 2 • Lớp 6–9",
    title: "Bứt phá phản xạ giao tiếp & ngữ pháp nền tảng",
    cefr: "A2 – B1",
    speed: "1.0x chuẩn tự nhiên",
    gradient: "from-indigo-600 via-blue-600 to-teal-500",
    summary:
      "Luyện nghe tình huống học đường, sửa lỗi âm đuôi quá khứ -ed, đọc hiểu phân tích ngữ cảnh và viết đoạn văn ngắn có AI chỉ lỗi trực quan.",
    highlights: [
      "Phân biệt phát âm đuôi -ed (/t/, /d/, /ɪd/) và trọng âm",
      "Viết đoạn văn 60–100 từ với bảng từ khóa gợi ý",
      "Đọc hiểu bấm tra từ tại chỗ & lưu ngay vào SRS",
      "Chế độ Rảnh tay (VAD) hội thoại liên tục không cần bấm chuột",
    ],
    scenarios: [
      "Thảo luận nhóm dự án Khoa học",
      "Hỏi đường & mua vé Bảo tàng",
      "Đặt bàn & gọi món ở nhà hàng",
      "Giao lưu bạn bè trại hè quốc tế",
      "Gian hàng Văn hóa & Ẩm thực Việt",
      "Phỏng vấn vào CLB Báo chí trường",
      "Khám sức khỏe & tư vấn y tế trường",
    ],
    sampleStudent: "I want go to the science club because it fun.",
    sampleAi:
      "That sounds great! How often does your science club meet after school?",
    sampleCorrection: "I want to go to the science club because it is fun.",
    sampleUpgrade: "I'd love to join the science club because it's super engaging!",
  },
  cap3: {
    badge: "Cấp 3 • Lớp 10–12",
    title: "Chinh phục học thuật, viết luận & phản xạ B2",
    cefr: "B1 – B2+",
    speed: "1.05x tốc độ tự nhiên",
    gradient: "from-slate-800 via-slate-700 to-emerald-700",
    summary:
      "Giao diện Focus Mode tối giản. Chấm bài luận theo 4 tiêu chí rubric (Task Response, Coherence, Vocabulary, Grammar), nâng cấp từ vựng học thuật và phỏng vấn chuyên sâu.",
    highlights: [
      "Chấm luận 140–220 từ theo rubric & gợi ý paraphrase B2/C1",
      "Luyện nghe bài giảng học thuật & chép chính tả Dictation",
      "Tranh biện tư duy phản biện & phỏng vấn học bổng",
      "Thống kê tiến độ chi tiết từng kỹ năng theo thời gian",
    ],
    scenarios: [
      "Phỏng vấn học bổng Đại học",
      "Tranh biện học thuật: AI & Giáo dục",
      "Thuyết trình dự án Khởi nghiệp xanh",
      "Xử lý thất lạc hành lý tại sân bay",
      "Diễn đàn Công dân Toàn cầu & Di sản",
      "Phỏng vấn thực tập hè bằng tiếng Anh",
      "Điều phối & giải quyết bất đồng nhóm",
    ],
    sampleStudent: "In my opinion, AI is very good for students study faster.",
    sampleAi:
      "Interesting point! How can high schools prevent over-reliance while using AI tutors?",
    sampleCorrection: "In my opinion, AI is very helpful for students to study faster.",
    sampleUpgrade:
      "From my perspective, AI tutors significantly accelerate personalized learning.",
  },
};

const SKILLS = [
  {
    icon: Award,
    title: "Ngữ pháp & Ôn Thi Lớp 1 → Lớp 9",
    color: "bg-indigo-600",
    desc: "46 chuyên đề & bộ đề ôn thi chuẩn GDPT 2018 (319 câu hỏi 4 dạng: Trắc nghiệm, Điền từ, Sửa lỗi, Viết lại câu), gồm Đề chuyển cấp Lớp 5 → 6 & Thi thử vào Lớp 10 đếm ngược.",
  },
  {
    icon: Volume2,
    title: "Dual-Engine TTS: Bản Xứ Đa Giọng + VieNeu 48kHz",
    color: "bg-teal-600",
    desc: "12+ giọng Tiếng Anh bản xứ Neural (Anh-Mỹ/Anh-Anh/Anh-Úc) luân phiên đa nhân vật trong bài Nghe & Đọc, tự động nạp sẵn Cache 2 lớp 0ms đổi tốc độ 0.75x + 25 giọng VieNeu-TTS 48kHz.",
  },
  {
    icon: Headphones,
    title: "Nghe hiểu (Listening Lab)",
    color: "bg-sky-500",
    desc: "30 bài nghe chuẩn GDPT 2018 (10 bài/cấp), chọn Anh-Mỹ/Anh-Anh, chỉnh tốc độ 0.75x–1.25x, điền từ, Dictation & huy hiệu hoàn thành.",
  },
  {
    icon: Mic,
    title: "Nói & Phát âm (Speaking Studio)",
    color: "bg-rose-500",
    desc: "30 bài Phonics Chants, nguyên âm Magic E, nối âm & bảo vệ nghiên cứu; thu âm WAV 16kHz kèm sóng âm & tự lưu từ sai vào Sổ tay Lỗi.",
  },
  {
    icon: BookOpen,
    title: "Đọc hiểu tương tác (Reading)",
    color: "bg-emerald-500",
    desc: "30 bài đọc song ngữ + truyện phân nhánh + Focus Mode, bấm tra từ tại chỗ, lưu SRS hoặc nhờ AI tạo bài đọc mới.",
  },
  {
    icon: PenTool,
    title: "Viết luận (Writing Coach)",
    color: "bg-amber-500",
    desc: "27 đề phân cấp từ viết câu ngắn đến Formal Letter & luận B2+, chấm 4 tiêu chí rubric, lưu lỗi vào Sổ tay Ôn tập & nâng cấp từ.",
  },
  {
    icon: MessageCircle,
    title: "Gia sư Giọng nói 1-kèm-1 & Song ngữ",
    color: "bg-violet-600",
    desc: "AI Live Voice Teacher tự chia lộ trình 4 chặng, chọn giọng hướng dẫn 100% Tiếng Anh hoặc Song ngữ thông minh (Việt đọc giọng Việt – Anh đọc giọng Anh), chấm từng chữ & nâng cấp bản xứ.",
  },
];

const AI_PROVIDERS = [
  {
    name: "Offline + VieNeu-TTS Local",
    badge: "Mặc định • Miễn phí",
    badgeCls: "bg-emerald-100 text-emerald-800",
    cost: "0 đ (Không cần API Key)",
    voice: "VieNeu-TTS 48kHz (25 giọng) hoặc Web Speech TTS + Phân tích ngữ âm cục bộ",
    bestFor: "Cài xong học ngay 198 bài học mẫu (54 bài Lớp 1–9), 46 chuyên đề Ngữ pháp, 12 đề Benchmark, 3 Mini-Games & lộ trình 3 tầng.",
  },
  {
    name: "Google Gemini",
    badge: "Khuyên dùng cho Voice",
    badgeCls: "bg-sky-100 text-sky-800",
    cost: "Có gói Free Tier từ Google AI Studio",
    voice: "Hiểu trực tiếp file thu âm WAV (Multimodal Audio)",
    bestFor: "Chat giọng nói phản xạ tự nhiên, chấm phát âm & viết luận chi tiết.",
  },
  {
    name: "OpenAI / Compatible",
    badge: "Chuẩn Neural TTS",
    badgeCls: "bg-violet-100 text-violet-800",
    cost: "Trả theo API Key (BYOK)",
    voice: "Whisper STT + Neural TTS MP3 phân vai theo cấp học",
    bestFor: "Giọng đọc AI siêu tự nhiên và tương thích mọi endpoint chuẩn OpenAI.",
  },
  {
    name: "Ollama Local",
    badge: "100% Nội bộ",
    badgeCls: "bg-amber-100 text-amber-800",
    cost: "0 đ (Chạy trên GPU/CPU máy cá nhân)",
    voice: "Kết hợp LLM nội bộ (Llama / Qwen / Gemma) + TTS máy",
    bestFor: "Gia đình muốn dữ liệu hội thoại không rời khỏi máy tính.",
  },
];

const FAQS = [
  {
    q: "Phần mềm có hoạt động khi không có Internet hoặc chưa có API Key không?",
    a: "Có. BrightPath English AI v2.0.0 tích hợp sẵn 198 bài học phân tầng Cơ bản → Vận dụng → Nâng cao từ Lớp 1 → Lớp 12 (54 bài chuyên sâu Lớp 1–9 + 135 thẻ từ vựng riêng theo lớp), 46 chuyên đề & bộ đề Ôn thi Ngữ pháp Lớp 1 → Lớp 9 (319 câu hỏi + đề chuyển cấp Lớp 5→6 & thi thử vào Lớp 10), 12 đề Kiểm tra Đánh giá Năng lực (gồm 9 đề chuẩn Lớp 1–9), 15 lộ trình Gia sư Giọng nói 1-kèm-1, Hội thoại Đa Giọng Bản Xứ & VieNeu-TTS 48kHz — chạy mượt trên cả Windows Desktop và Mobile Web / PWA (/app/).",
  },
  {
    q: "Dữ liệu học tập và API Key của gia đình có an toàn không?",
    a: "Toàn bộ hồ sơ học sinh, lịch sử hội thoại và API Key được lưu cục bộ trong SQLite trên máy tính (AppData), không gửi về máy chủ trung gian. Khu vực cài đặt có thể khóa bằng mã PIN Phụ huynh và mọi lượt chat đều đi qua bộ lọc an toàn học đường K-12.",
  },
  {
    q: "Máy tính Windows cần cài thêm gì để chạy được?",
    a: "Phần mềm chỉ nặng khoảng 5.5 MB (bộ cài Setup) nhờ kiến trúc Tauri v2 + Rust và dùng sẵn Microsoft Edge WebView2 có sẵn trên Windows 10/11. Với bản Portable (.zip), bạn chỉ cần giải nén và chạy trực tiếp file brightpath-english-ai.exe.",
  },
  {
    q: "Làm sao để dùng chế độ Giao tiếp Rảnh tay (Hands-free)?",
    a: "Trong mục Giao tiếp AI, bạn bấm nút 'Rảnh tay' trên thanh công cụ. Hệ thống sẽ tự động thu âm qua micro, phát hiện khoảng lặng 1.3 giây khi bạn dứt câu để gửi cho AI, phát giọng AI trả lời xong và tự động bật micro cho lượt tiếp theo.",
  },
];

export function App() {
  const [activeLevel, setActiveLevel] = useState<LevelKey>("cap1");
  const [openFaq, setOpenFaq] = useState<number | null>(0);
  const currentLevel = LEVEL_DATA[activeLevel];

  return (
    <div className="min-h-screen bg-slate-50 text-slate-900">
      {/* Top Navbar */}
      <header className="sticky top-0 z-40 border-b border-slate-200/80 bg-white/90 backdrop-blur-md">
        <div className="mx-auto flex max-w-6xl items-center justify-between px-4 py-3.5 sm:px-6">
          <a href="#" className="flex items-center gap-2.5">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-gradient-to-br from-blue-700 to-sky-500 text-white shadow-sm">
              <Sparkles className="h-5 w-5" />
            </div>
            <div>
              <div className="text-base font-extrabold tracking-tight text-slate-900">
                {RELEASE_CONFIG.appName}
              </div>
              <div className="text-[11px] font-semibold text-slate-500">
                Gia sư Tiếng Anh K-12 • v{RELEASE_CONFIG.version}
              </div>
            </div>
          </a>

          <nav className="hidden items-center gap-6 text-sm font-semibold text-slate-600 md:flex">
            <a href="#levels" className="hover:text-blue-600 transition">
              Lộ trình K-12
            </a>
            <a href="#skills" className="hover:text-blue-600 transition">
              5 Kỹ năng AI
            </a>
            <a href="#providers" className="hover:text-blue-600 transition">
              Động cơ AI
            </a>
            <a href="#guide" className="hover:text-blue-600 transition">
              Hướng dẫn & FAQ
            </a>
          </nav>

          <div className="flex items-center gap-2.5">
            <a
              href={RELEASE_CONFIG.mobilePwaPath}
              className="hidden sm:inline-flex items-center gap-1.5 rounded-xl border border-emerald-200 bg-emerald-50 px-3.5 py-2 text-xs font-bold text-emerald-800 hover:bg-emerald-100"
            >
              <Smartphone className="h-3.5 w-3.5" />
              Mở trên Điện thoại
            </a>
            <a
              href={getRepoUrl()}
              target="_blank"
              rel="noreferrer"
              className="hidden items-center gap-1.5 rounded-xl border border-slate-300 px-3.5 py-2 text-xs font-bold text-slate-700 hover:bg-slate-100 sm:inline-flex"
            >
              GitHub
              <ExternalLink className="h-3.5 w-3.5" />
            </a>
            <a
              href={getSetupDownloadUrl()}
              className="inline-flex items-center gap-1.5 rounded-xl bg-blue-600 px-4 py-2 text-xs font-bold text-white shadow-sm hover:bg-blue-700 transition"
            >
              <Download className="h-4 w-4" />
              Tải miễn phí
            </a>
          </div>
        </div>
      </header>

      {/* Hero Section */}
      <section className="relative overflow-hidden border-b border-slate-200 bg-gradient-to-br from-slate-900 via-blue-950 to-indigo-950 text-white">
        <div className="mx-auto grid max-w-6xl grid-cols-1 items-center gap-10 px-4 py-14 sm:px-6 lg:grid-cols-12 lg:py-20">
          <div className="space-y-6 lg:col-span-7">
            <div className="inline-flex flex-wrap items-center gap-2 rounded-full border border-sky-400/30 bg-sky-500/15 px-3.5 py-1 text-xs font-bold text-sky-200">
              <ShieldCheck className="h-4 w-4 text-emerald-400" />
              <span>An toàn cho trẻ em K-12</span>
              <span>•</span>
              <span>Tauri v2 + Rust siêu nhẹ</span>
              <span>•</span>
              <span>Windows 10/11 x64</span>
            </div>

            <h1 className="text-3xl font-extrabold leading-tight tracking-tight sm:text-5xl">
              Gia sư Tiếng Anh AI toàn diện cho học sinh{" "}
              <span className="bg-gradient-to-r from-amber-300 via-sky-300 to-emerald-300 bg-clip-text text-transparent">
                Cấp 1, Cấp 2 & Cấp 3
              </span>
            </h1>

            <p className="max-w-xl text-base text-slate-300 leading-relaxed sm:text-lg">
              Luyện đủ <strong>Nghe – Nói phát âm – Đọc – Viết – Giao tiếp giọng nói rảnh tay</strong>. Hỗ trợ chạy ngay ở chế độ Offline miễn phí hoặc kết nối Google Gemini, OpenAI, Ollama Local chỉ với một cú nhấp chuột.
            </p>

            {/* Primary Download CTAs */}
            <div className="flex flex-wrap items-center gap-3 pt-1">
              <a
                href={getSetupDownloadUrl()}
                className="inline-flex items-center gap-2.5 rounded-2xl bg-gradient-to-r from-amber-400 to-orange-400 px-6 py-3.5 text-sm font-extrabold text-slate-950 shadow-lg transition hover:brightness-105"
              >
                <Download className="h-5 w-5" />
                Tải Bộ Cài Đặt Windows (.exe)
              </a>
              <a
                href={getPortableDownloadUrl()}
                className="inline-flex items-center gap-2 rounded-2xl border border-white/25 bg-white/10 px-5 py-3.5 text-sm font-bold text-white backdrop-blur-xs transition hover:bg-white/20"
              >
                <Archive className="h-4 w-4" />
                Tải Bản Portable (.zip)
              </a>
              <a
                href={RELEASE_CONFIG.mobilePwaPath}
                className="inline-flex items-center gap-2 rounded-2xl border border-emerald-300/40 bg-emerald-500/20 px-5 py-3.5 text-sm font-bold text-emerald-100 backdrop-blur-xs transition hover:bg-emerald-500/30"
              >
                <Smartphone className="h-4 w-4" />
                Học ngay trên Điện thoại (Mobile PWA)
              </a>
            </div>

            <div className="flex flex-wrap items-center gap-4 text-xs text-slate-300">
              <span>Phiên bản {RELEASE_CONFIG.releaseTag}</span>
              <span>•</span>
              <a
                href={getReleasesUrl()}
                target="_blank"
                rel="noreferrer"
                className="underline decoration-slate-500 hover:text-white"
              >
                Ghi chú phát hành (GitHub Releases)
              </a>
              <span>•</span>
              <a
                href={getChecksumUrl()}
                target="_blank"
                rel="noreferrer"
                className="underline decoration-slate-500 hover:text-white"
              >
                SHA256SUMS.txt
              </a>
            </div>
          </div>

          {/* Interactive Voice Roleplay Mockup Card */}
          <div className="lg:col-span-5">
            <div className="rounded-3xl border border-white/15 bg-white/10 p-4 shadow-2xl backdrop-blur-md">
              <div className="rounded-2xl bg-white p-4 text-slate-900 shadow-inner space-y-3">
                <div className="flex items-center justify-between border-b border-slate-100 pb-2.5">
                  <div className="flex items-center gap-2">
                    <span className="flex h-8 w-8 items-center justify-center rounded-full bg-violet-100 text-sm">
                      🎭
                    </span>
                    <div>
                      <div className="text-xs font-extrabold text-slate-900">
                        Gia sư Giao tiếp AI • {currentLevel.badge}
                      </div>
                      <div className="text-[11px] font-semibold text-emerald-600">
                        ● Rảnh tay VAD đang hoạt động
                      </div>
                    </div>
                  </div>
                  <span className="rounded-full bg-amber-100 px-2.5 py-0.5 text-[11px] font-bold text-amber-800">
                    +25 XP
                  </span>
                </div>

                {/* Student bubble */}
                <div className="flex justify-end">
                  <div className="max-w-[85%] rounded-2xl rounded-tr-sm bg-indigo-600 px-3.5 py-2.5 text-xs font-medium text-white">
                    "{currentLevel.sampleStudent}"
                  </div>
                </div>

                {/* AI reply + inline coaching */}
                <div className="rounded-2xl rounded-tl-sm border border-violet-200 bg-violet-50/40 p-3 space-y-2 text-xs">
                  <div className="flex items-start justify-between gap-2">
                    <p className="font-semibold text-slate-900">
                      {currentLevel.sampleAi}
                    </p>
                    <span className="shrink-0 rounded-lg bg-violet-100 p-1 text-violet-700">
                      <Volume2 className="h-3.5 w-3.5" />
                    </span>
                  </div>
                  <div className="rounded-lg bg-rose-50 px-2.5 py-1.5 text-[11px] text-rose-900">
                    ✏️ <strong>Sửa ngữ pháp:</strong>{" "}
                    <span className="font-bold text-emerald-800">
                      {currentLevel.sampleCorrection}
                    </span>
                  </div>
                  <div className="rounded-lg bg-emerald-50 px-2.5 py-1.5 text-[11px] text-emerald-950">
                    ✨ <strong>Nói tự nhiên hơn:</strong> {currentLevel.sampleUpgrade}
                  </div>
                </div>

                <div className="flex items-center justify-between rounded-xl bg-slate-100 px-3 py-2 text-[11px] font-semibold text-slate-600">
                  <span className="flex items-center gap-1.5">
                    <Mic className="h-3.5 w-3.5 text-rose-500" />
                    Nhấn giữ Space hoặc bật Rảnh tay
                  </span>
                  <span className="text-indigo-700">3/3 mục tiêu ✓</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Adaptive K-12 Levels Showcase */}
      <section id="levels" className="mx-auto max-w-6xl px-4 py-14 sm:px-6">
        <div className="text-center space-y-2">
          <span className="rounded-full bg-indigo-100 px-3 py-1 text-xs font-bold uppercase text-indigo-700">
            Lộ trình cá nhân hóa K-12
          </span>
          <h2 className="text-2xl font-extrabold text-slate-900 sm:text-3xl">
            Tự động thích ứng theo từng cấp học
          </h2>
          <p className="mx-auto max-w-2xl text-sm text-slate-600 sm:text-base">
            Tạo nhiều hồ sơ cho anh/chị em trên cùng một máy tính. Từ giao diện, tốc độ đọc đến độ khó AI tự điều chỉnh theo khối lớp 1–12.
          </p>
        </div>

        <div className="mt-8 flex justify-center gap-2.5">
          {(["cap1", "cap2", "cap3"] as const).map((lv) => (
            <button
              key={lv}
              onClick={() => setActiveLevel(lv)}
              className={`rounded-2xl px-5 py-2.5 text-sm font-bold transition cursor-pointer ${activeLevel === lv
                ? "bg-slate-900 text-white shadow-md"
                : "border border-slate-200 bg-white text-slate-700 hover:bg-slate-100"
                }`}
            >
              {LEVEL_DATA[lv].badge}
            </button>
          ))}
        </div>

        <div className="mt-6 overflow-hidden rounded-3xl border border-slate-200 bg-white shadow-sm">
          <div className={`bg-gradient-to-r ${currentLevel.gradient} p-6 text-white`}>
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="rounded-full bg-white/20 px-3 py-1 text-xs font-bold backdrop-blur-xs">
                {currentLevel.badge} • CEFR {currentLevel.cefr}
              </span>
              <span className="text-xs font-semibold text-white/90">
                🔊 Tốc độ mặc định: {currentLevel.speed}
              </span>
            </div>
            <h3 className="mt-3 text-2xl font-extrabold">{currentLevel.title}</h3>
            <p className="mt-1.5 max-w-3xl text-sm text-white/90">
              {currentLevel.summary}
            </p>
          </div>

          <div className="grid grid-cols-1 gap-6 p-6 md:grid-cols-2">
            <div>
              <h4 className="text-xs font-bold uppercase tracking-wide text-slate-500">
                Điểm nổi bật chương trình
              </h4>
              <ul className="mt-3 space-y-2.5">
                {currentLevel.highlights.map((h) => (
                  <li key={h} className="flex items-start gap-2.5 text-sm text-slate-800">
                    <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-600" />
                    <span>{h}</span>
                  </li>
                ))}
              </ul>
            </div>

            <div>
              <h4 className="text-xs font-bold uppercase tracking-wide text-slate-500">
                7 Kịch bản Giao tiếp Roleplay tích hợp sẵn
              </h4>
              <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
                {currentLevel.scenarios.map((sc) => (
                  <div
                    key={sc}
                    className="rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-xs font-semibold text-slate-800"
                  >
                    🎭 {sc}
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* 5 Skills + SRS */}
      <section id="skills" className="border-y border-slate-200 bg-white py-14">
        <div className="mx-auto max-w-6xl px-4 sm:px-6">
          <div className="text-center space-y-2">
            <span className="rounded-full bg-sky-100 px-3 py-1 text-xs font-bold uppercase text-sky-700">
              Đầy đủ 4+1 Kỹ năng & Ghi nhớ thông minh
            </span>
            <h2 className="text-2xl font-extrabold text-slate-900 sm:text-3xl">
              Mọi công cụ cần thiết trong một ứng dụng nhẹ mượt
            </h2>
          </div>

          <div className="mt-8 grid grid-cols-1 gap-5 md:grid-cols-2 lg:grid-cols-3">
            {SKILLS.map((sk) => {
              const Icon = sk.icon;
              return (
                <div
                  key={sk.title}
                  className="rounded-2xl border border-slate-200 bg-slate-50/70 p-6 transition hover:-translate-y-0.5 hover:bg-white hover:shadow-md"
                >
                  <div
                    className={`flex h-11 w-11 items-center justify-center rounded-xl ${sk.color} text-white shadow-xs`}
                  >
                    <Icon className="h-5 w-5" />
                  </div>
                  <h3 className="mt-4 text-base font-bold text-slate-900">
                    {sk.title}
                  </h3>
                  <p className="mt-1.5 text-sm text-slate-600 leading-relaxed">
                    {sk.desc}
                  </p>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* AI Providers Comparison */}
      <section id="providers" className="mx-auto max-w-6xl px-4 py-14 sm:px-6">
        <div className="text-center space-y-2">
          <span className="rounded-full bg-violet-100 px-3 py-1 text-xs font-bold uppercase text-violet-700">
            Kiến trúc Hybrid AI
          </span>
          <h2 className="text-2xl font-extrabold text-slate-900 sm:text-3xl">
            Linh hoạt từ Offline miễn phí đến Cloud & AI nội bộ
          </h2>
          <p className="mx-auto max-w-2xl text-sm text-slate-600">
            Phụ huynh chủ động chọn động cơ AI trong phần Cài đặt (có khóa PIN bảo vệ). API Key được lưu an toàn ở tầng Rust backend.
          </p>
        </div>

        <div className="mt-8 grid grid-cols-1 gap-4 md:grid-cols-2">
          {AI_PROVIDERS.map((p) => (
            <div
              key={p.name}
              className="rounded-2xl border border-slate-200 bg-white p-5 shadow-xs space-y-3"
            >
              <div className="flex items-center justify-between gap-2">
                <h3 className="flex items-center gap-2 text-lg font-bold text-slate-900">
                  <Cpu className="h-5 w-5 text-blue-600" />
                  {p.name}
                </h3>
                <span className={`rounded-full px-3 py-0.5 text-xs font-bold ${p.badgeCls}`}>
                  {p.badge}
                </span>
              </div>
              <div className="space-y-1.5 text-sm text-slate-700">
                <div>
                  <strong>Chi phí:</strong> {p.cost}
                </div>
                <div>
                  <strong>Giọng nói & Âm thanh:</strong> {p.voice}
                </div>
                <div className="text-slate-600">
                  <strong>Phù hợp:</strong> {p.bestFor}
                </div>
              </div>
            </div>
          ))}
        </div>
      </section>

      {/* Setup Guide & FAQ */}
      <section id="guide" className="border-t border-slate-200 bg-white py-14">
        <div className="mx-auto max-w-6xl px-4 sm:px-6 space-y-12">
          <div>
            <h2 className="text-center text-2xl font-extrabold text-slate-900 sm:text-3xl">
              Bắt đầu sử dụng chỉ trong 3 bước
            </h2>
            <div className="mt-8 grid grid-cols-1 gap-5 md:grid-cols-3">
              <div className="rounded-2xl border border-slate-200 bg-slate-50 p-5 space-y-2">
                <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-blue-600 text-sm font-extrabold text-white">
                  1
                </div>
                <h3 className="font-bold text-slate-900 flex items-center gap-1.5">
                  <Download className="h-4 w-4 text-blue-600" />
                  Tải và Cài đặt trên Windows
                </h3>
                <p className="text-sm text-slate-600">
                  Chạy file <code>Setup.exe</code> (~5.5 MB) hoặc giải nén bản Portable <code>.zip</code>. Hỗ trợ Windows 10/11 64-bit với WebView2 sẵn có.
                </p>
              </div>
              <div className="rounded-2xl border border-slate-200 bg-slate-50 p-5 space-y-2">
                <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-amber-500 text-sm font-extrabold text-white">
                  2
                </div>
                <h3 className="font-bold text-slate-900 flex items-center gap-1.5">
                  <Award className="h-4 w-4 text-amber-600" />
                  Chọn hồ sơ hoặc Làm Placement Test
                </h3>
                <p className="text-sm text-slate-600">
                  Dùng thử ngay 3 hồ sơ mẫu (Cấp 1, 2, 3) hoặc tạo hồ sơ riêng cho bé và làm 15 câu kiểm tra xếp lớp nhanh. Có thể xuất/nhập tiến độ JSON giữa Windows và Điện thoại.
                </p>
              </div>
              <div className="rounded-2xl border border-slate-200 bg-slate-50 p-5 space-y-2">
                <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-emerald-600 text-sm font-extrabold text-white">
                  3
                </div>
                <h3 className="font-bold text-slate-900 flex items-center gap-1.5">
                  <KeyRound className="h-4 w-4 text-emerald-600" />
                  Tùy chọn cấu hình API Key & PIN
                </h3>
                <p className="text-sm text-slate-600">
                  Học ngay chế độ Offline miễn phí, hoặc vào mục <strong>Phụ huynh & Cài đặt</strong> để dán Gemini/OpenAI Key và đặt mã PIN bảo vệ.
                </p>
              </div>
            </div>
          </div>

          {/* FAQ */}
          <div className="mx-auto max-w-3xl">
            <h3 className="flex items-center justify-center gap-2 text-xl font-extrabold text-slate-900">
              <HelpCircle className="h-5 w-5 text-blue-600" />
              Câu hỏi thường gặp (FAQ)
            </h3>
            <div className="mt-5 space-y-2.5">
              {FAQS.map((f, idx) => {
                const open = openFaq === idx;
                return (
                  <div
                    key={f.q}
                    className="rounded-2xl border border-slate-200 bg-slate-50 overflow-hidden"
                  >
                    <button
                      onClick={() => setOpenFaq(open ? null : idx)}
                      className="flex w-full items-center justify-between gap-4 px-5 py-4 text-left text-sm font-bold text-slate-900 cursor-pointer"
                    >
                      <span>{f.q}</span>
                      <ChevronDown
                        className={`h-4 w-4 shrink-0 text-slate-500 transition ${open ? "rotate-180" : ""
                          }`}
                      />
                    </button>
                    {open && (
                      <div className="border-t border-slate-200 bg-white px-5 py-3.5 text-sm text-slate-600 leading-relaxed">
                        {f.a}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      </section>

      {/* Footer */}
      <footer className="border-t border-slate-200 bg-slate-900 py-8 text-slate-400">
        <div className="mx-auto flex max-w-6xl flex-col items-center justify-between gap-4 px-4 text-xs sm:flex-row sm:px-6">
          <div className="flex items-center gap-2 text-white font-semibold">
            <Lock className="h-4 w-4 text-emerald-400" />
            <span>
              {RELEASE_CONFIG.appName} v{RELEASE_CONFIG.version} • Dữ liệu học tập lưu cục bộ an toàn
            </span>
          </div>
          <div className="flex flex-wrap items-center gap-4">
            <a
              href={getRepoUrl()}
              target="_blank"
              rel="noreferrer"
              className="hover:text-white"
            >
              Mã nguồn GitHub
            </a>
            <a
              href={getReleasesUrl()}
              target="_blank"
              rel="noreferrer"
              className="hover:text-white"
            >
              Tải các phiên bản
            </a>
            <a
              href={getChecksumUrl()}
              target="_blank"
              rel="noreferrer"
              className="hover:text-white"
            >
              SHA-256 Checksums
            </a>
          </div>
        </div>
      </footer>
    </div>
  );
}

export default App;

