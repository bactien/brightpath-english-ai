import { useState } from "react";
import { X } from "lucide-react";
import { api } from "../services/api";
import { inferSchoolLevelFromGrade } from "../theme";
import type { StudentProfile } from "../types";

interface ProfileModalProps {
  open: boolean;
  onClose: () => void;
  onCreated: (p: StudentProfile) => void;
}

const AVATARS = ["🦁", "🐼", "🦊", "🚀", "🌟", "🦉", "🎓", "🐬"];

export function ProfileModal({ open, onClose, onCreated }: ProfileModalProps) {
  const [name, setName] = useState("");
  const [grade, setGrade] = useState(5);
  const [avatar, setAvatar] = useState("🐼");
  const [dailyGoal, setDailyGoal] = useState(15);
  const [saving, setSaving] = useState(false);

  if (!open) return null;

  const { schoolLevel, defaultCefr } = inferSchoolLevelFromGrade(grade);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    setSaving(true);
    try {
      const created = await api.createProfile({
        name: name.trim(),
        grade,
        schoolLevel,
        cefrLevel: defaultCefr,
        avatar,
        dailyGoalMinutes: dailyGoal,
      });
      onCreated(created);
      setName("");
      onClose();
    } catch (err) {
      console.error(err);
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-xs">
      <div className="w-full max-w-md rounded-2xl bg-white p-6 shadow-xl">
        <div className="flex items-center justify-between">
          <h3 className="text-lg font-bold text-slate-900">
            Tạo hồ sơ học sinh mới
          </h3>
          <button
            onClick={onClose}
            className="rounded-lg p-1 text-slate-400 hover:bg-slate-100 cursor-pointer"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="mt-4 space-y-4">
          <div>
            <label className="text-xs font-bold text-slate-700">Tên học sinh</label>
            <input
              required
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Ví dụ: Bảo Ngọc"
              className="mt-1 w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm"
            />
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="text-xs font-bold text-slate-700">Khối lớp (1–12)</label>
              <select
                value={grade}
                onChange={(e) => setGrade(Number(e.target.value))}
                className="mt-1 w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"
              >
                {Array.from({ length: 12 }, (_, i) => i + 1).map((g) => (
                  <option key={g} value={g}>
                    Lớp {g} ({g <= 5 ? "Cấp 1" : g <= 9 ? "Cấp 2" : "Cấp 3"})
                  </option>
                ))}
              </select>
            </div>
            <div>
              <label className="text-xs font-bold text-slate-700">
                Mục tiêu (phút/ngày)
              </label>
              <input
                type="number"
                min={5}
                max={120}
                value={dailyGoal}
                onChange={(e) => setDailyGoal(Number(e.target.value))}
                className="mt-1 w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
          </div>

          <div>
            <label className="text-xs font-bold text-slate-700">Chọn Avatar</label>
            <div className="mt-1.5 flex flex-wrap gap-2">
              {AVATARS.map((av) => (
                <button
                  key={av}
                  type="button"
                  onClick={() => setAvatar(av)}
                  className={`flex h-10 w-10 items-center justify-center rounded-xl border text-xl cursor-pointer ${
                    avatar === av
                      ? "border-indigo-600 bg-indigo-50"
                      : "border-slate-200 hover:bg-slate-50"
                  }`}
                >
                  {av}
                </button>
              ))}
            </div>
          </div>

          <div className="rounded-xl bg-slate-50 px-3.5 py-2 text-xs text-slate-600">
            Hệ thống tự xếp lộ trình khởi đầu: <strong>{schoolLevel.toUpperCase()}</strong> • Trình độ{" "}
            <strong>{defaultCefr}</strong> kèm bộ từ vựng SRS mẫu.
          </div>

          <div className="flex justify-end gap-2 pt-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-xl border border-slate-300 px-4 py-2 text-sm font-semibold text-slate-700 cursor-pointer"
            >
              Huỷ
            </button>
            <button
              type="submit"
              disabled={saving}
              className="rounded-xl bg-indigo-600 px-5 py-2 text-sm font-bold text-white hover:bg-indigo-700 disabled:opacity-50 cursor-pointer"
            >
              {saving ? "Đang tạo..." : "Tạo hồ sơ"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

