import { playClickPop } from "../services/sfx";
import type { GradeFilter, TierFilter } from "../services/curriculum";

interface GradeTierFilterProps {
  gradeFilter: GradeFilter;
  tierFilter: TierFilter;
  profileGrade: number;
  onChangeGrade: (g: GradeFilter) => void;
  onChangeTier: (t: TierFilter) => void;
  grades?: number[];
}

export function GradeTierFilter({
  gradeFilter,
  tierFilter,
  profileGrade,
  onChangeGrade,
  onChangeTier,
  grades = [1, 2, 3, 4, 5, 6, 7, 8, 9],
}: GradeTierFilterProps) {
  return (
    <div className="mt-3 flex flex-col gap-2 rounded-xl border border-slate-200 bg-slate-50/70 p-3 sm:flex-row sm:flex-wrap sm:items-center sm:justify-between">
      <div className="flex flex-wrap items-center gap-1">
        <span className="mr-1 text-[11px] font-bold uppercase text-slate-500">
          Lớp:
        </span>
        <button
          type="button"
          onClick={() => {
            playClickPop();
            onChangeGrade("all");
          }}
          className={`rounded-lg px-2.5 py-1 text-xs font-bold transition cursor-pointer ${
            gradeFilter === "all"
              ? "bg-slate-900 text-white"
              : "bg-white border border-slate-200 text-slate-600 hover:bg-slate-100"
          }`}
        >
          Tất cả
        </button>
        {grades.map((g) => {
          const active = gradeFilter === g;
          const isMine = profileGrade === g;
          return (
            <button
              key={g}
              type="button"
              onClick={() => {
                playClickPop();
                onChangeGrade(g);
              }}
              className={`rounded-lg px-2.5 py-1 text-xs font-bold transition cursor-pointer ${
                active
                  ? "bg-indigo-600 text-white shadow-xs"
                  : isMine
                    ? "border border-emerald-300 bg-emerald-50 text-emerald-800 hover:bg-emerald-100"
                    : "border border-slate-200 bg-white text-slate-700 hover:bg-slate-100"
              }`}
              title={isMine ? "Lớp hiện tại trên hồ sơ" : `Lọc bài Lớp ${g}`}
            >
              L{g}
            </button>
          );
        })}
      </div>

      <div className="flex flex-wrap items-center gap-1">
        <span className="mr-1 text-[11px] font-bold uppercase text-slate-500">
          Mức độ:
        </span>
        {(
          [
            { id: "all", label: "Tất cả" },
            { id: "basic", label: "Cơ bản" },
            { id: "intermediate", label: "Vận dụng" },
            { id: "advanced", label: "Nâng cao" },
          ] as const
        ).map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => {
              playClickPop();
              onChangeTier(t.id);
            }}
            className={`rounded-lg px-2.5 py-1 text-xs font-bold transition cursor-pointer ${
              tierFilter === t.id
                ? "bg-amber-500 text-white shadow-xs"
                : "border border-slate-200 bg-white text-slate-700 hover:bg-slate-100"
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>
    </div>
  );
}

