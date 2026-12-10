import type { CompetencyReport } from "../types";

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/** Generates a clean printable HTML report for parents (supports Print -> Save as PDF). */
export function buildParentReportHtml(report: CompetencyReport): string {
  const generatedAt = new Date().toLocaleString("vi-VN");
  const unlockedBadges = report.achievements.filter((a) => a.unlocked);

  const skillRows = report.radarAxes
    .map(
      (ax) => `
      <tr>
        <td><strong>${escapeHtml(ax.labelVi)}</strong></td>
        <td>${ax.score}/100</td>
        <td>${ax.completedCount}</td>
        <td>${
          ax.status === "strong"
            ? '<span class="pill ok">Vững vàng</span>'
            : ax.status === "steady"
              ? '<span class="pill mid">Đang tiến bộ</span>'
              : '<span class="pill warn">Cần ưu tiên</span>'
        }</td>
        <td>${escapeHtml(ax.weaknessNoteVi)}</td>
      </tr>`
    )
    .join("");

  const assessmentRows =
    report.recentAssessments.length > 0
      ? report.recentAssessments
          .slice(0, 8)
          .map(
            (a) => `
        <tr>
          <td>${escapeHtml(a.title)}</td>
          <td>${a.correctCount}/${a.totalQuestions} (${a.score}/100)</td>
          <td>${escapeHtml(a.summaryVi)}</td>
          <td>${escapeHtml(a.createdAt.slice(0, 10))}</td>
        </tr>`
          )
          .join("")
      : '<tr><td colspan="4">Chưa có bài kiểm tra đánh giá tổng hợp nào.</td></tr>';

  const snapshots = report.snapshots ?? [];
  const trendRows =
    snapshots.length > 0
      ? snapshots
          .map(
            (s) => `
        <tr>
          <td>${escapeHtml(s.createdAt.slice(0, 10))}</td>
          <td><strong>${s.overallScore}/100</strong></td>
          <td>${s.listeningScore}</td>
          <td>${s.speakingScore}</td>
          <td>${s.readingScore}</td>
          <td>${s.writingScore}</td>
          <td>${s.vocabScore}</td>
        </tr>`
          )
          .join("")
      : '<tr><td colspan="7">Chưa có mốc xu hướng theo thời gian.</td></tr>';

  return `<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8" />
  <title>Báo cáo Năng lực Tiếng Anh - ${escapeHtml(report.profile.name)}</title>
  <style>
    body { font-family: "Segoe UI", Arial, sans-serif; color: #0f172a; margin: 32px auto; max-width: 900px; line-height: 1.55; }
    .header { background: linear-gradient(135deg, #2563eb, #0ea5e9); color: #fff; padding: 24px 28px; border-radius: 16px; }
    .header h1 { margin: 0 0 6px; font-size: 22px; }
    .header p { margin: 0; opacity: 0.92; font-size: 14px; }
    .grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; margin: 20px 0; }
    .stat { border: 1px solid #cbd5e1; border-radius: 12px; padding: 14px; background: #f8fafc; }
    .stat .label { font-size: 12px; color: #475569; text-transform: uppercase; font-weight: 700; }
    .stat .val { font-size: 22px; font-weight: 800; color: #0f172a; margin-top: 4px; }
    h2 { font-size: 16px; margin: 24px 0 10px; border-left: 4px solid #2563eb; padding-left: 10px; }
    table { width: 100%; border-collapse: collapse; font-size: 13px; }
    th, td { border: 1px solid #e2e8f0; padding: 9px 10px; text-align: left; }
    th { background: #f1f5f9; font-weight: 700; }
    .pill { display: inline-block; padding: 2px 8px; border-radius: 999px; font-size: 11px; font-weight: 700; }
    .ok { background: #dcfce7; color: #166534; }
    .mid { background: #dbeafe; color: #1e40af; }
    .warn { background: #fef3c7; color: #92400e; }
    .box { border: 1px solid #e2e8f0; border-radius: 12px; padding: 14px 16px; background: #fff; }
    ul { margin: 6px 0; padding-left: 20px; }
    .badges { display: flex; flex-wrap: wrap; gap: 8px; }
    .badge { background: #fef9c3; border: 1px solid #fde047; border-radius: 10px; padding: 5px 10px; font-size: 12px; font-weight: 600; }
    @media print { body { margin: 12px; } }
  </style>
</head>
<body>
  <div class="header">
    <h1>Báo cáo Tiến độ & Năng lực Tiếng Anh K-12 — BrightPath English AI</h1>
    <p>Học sinh: <strong>${escapeHtml(report.profile.name)}</strong> • Lớp ${report.profile.grade} (${escapeHtml(report.profile.schoolLevel.toUpperCase())}) • Xuất ngày ${escapeHtml(generatedAt)}</p>
  </div>

  <div class="grid">
    <div class="stat"><div class="label">Điểm năng lực chung</div><div class="val">${report.overallScore}/100</div></div>
    <div class="stat"><div class="label">CEFR ước tính</div><div class="val">${escapeHtml(report.estimatedCefr)}</div></div>
    <div class="stat"><div class="label">Thời gian 7 ngày</div><div class="val">${report.weeklyMinutes} phút</div></div>
    <div class="stat"><div class="label">XP & Chuỗi ngày</div><div class="val">${report.profile.xp} XP • ${report.profile.streakDays} ngày</div></div>
  </div>

  <h2>Nhận xét Tổng quan cho Phụ huynh</h2>
  <div class="box">${escapeHtml(report.parentSummaryVi)}</div>

  <h2>Hồ sơ Năng lực 6 Trục</h2>
  <table>
    <thead><tr><th>Kỹ năng</th><th>Điểm TB</th><th>Số bài / Từ đã nhớ</th><th>Trạng thái</th><th>Chẩn đoán & Gợi ý</th></tr></thead>
    <tbody>${skillRows}</tbody>
  </table>

  <h2>Điểm mạnh & Kỹ năng cần ưu tiên</h2>
  <div class="box">
    <strong>Điểm mạnh nổi bật:</strong>
    <ul>${report.strengthsVi.map((s) => `<li>${escapeHtml(s)}</li>`).join("")}</ul>
    <strong>Lỗ hổng & Hướng luyện bù:</strong>
    <ul>${report.skillGapsVi.map((g) => `<li>${escapeHtml(g)}</li>`).join("")}</ul>
  </div>

  <h2>Lịch sử Kiểm tra Đánh giá Tổng hợp</h2>
  <table>
    <thead><tr><th>Bài kiểm tra</th><th>Kết quả</th><th>Nhận xét</th><th>Ngày làm</th></tr></thead>
    <tbody>${assessmentRows}</tbody>
  </table>

  <h2>Xu hướng Năng lực Theo Thời gian</h2>
  <table>
    <thead><tr><th>Ngày ghi nhận</th><th>Chung</th><th>Nghe</th><th>Nói</th><th>Đọc</th><th>Viết</th><th>Từ vựng</th></tr></thead>
    <tbody>${trendRows}</tbody>
  </table>

  <h2>Phân tích Đặc thù Học sinh Việt Nam & Kế hoạch 7 Ngày Tới</h2>
  <div class="box">
    <strong>Phân tích lỗi cần lưu ý:</strong>
    <ul>${(report.vietnameseErrorSummary ?? ["Chưa có lỗi tồn đọng."]).map((e) => `<li>${escapeHtml(e)}</li>`).join("")}</ul>
    <strong>Lộ trình 7 ngày khuyến nghị cho Phụ huynh:</strong>
    <ul>${(report.sevenDayPlanVi ?? []).map((p) => `<li>${escapeHtml(p)}</li>`).join("")}</ul>
  </div>

  <h2>Huy hiệu đạt được (${unlockedBadges.length}/${report.achievements.length})</h2>
  <div class="badges">
    ${
      unlockedBadges.length > 0
        ? unlockedBadges.map((b) => `<span class="badge">${escapeHtml(b.icon)} ${escapeHtml(b.titleVi)}</span>`).join("")
        : "<span>Học sinh đang tích lũy điểm XP để mở khóa huy hiệu đầu tiên.</span>"
    }
  </div>
</body>
</html>`;
}

