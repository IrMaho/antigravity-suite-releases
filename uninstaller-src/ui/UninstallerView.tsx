import { useState } from 'react';
import { AlertTriangle, CheckCircle2, RotateCcw, ShieldAlert, Trash2 } from 'lucide-react';
import { api } from '../api';
import type { AppLang, UninstallOptions, UninstallReport } from '../types';

interface Props {
  lang: AppLang;
  onToast: (msg: string, ok?: boolean) => void;
}

export function UninstallerView({ lang, onToast }: Props) {
  const isFa = lang === 'fa';
  const [opts, setOpts] = useState<UninstallOptions>({
    revert_ide_patches: true,
    remove_extensions: true,
    remove_harness: true,
    reset_cache_and_region: false,
    delete_profiles: false,
    remove_shortcuts: true,
    dry_run: false,
  });
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<UninstallReport | null>(null);

  const run = async (dryRun: boolean) => {
    setBusy(true);
    try {
      const res = await api.runUninstall({ ...opts, dry_run: dryRun });
      setReport(res);
      onToast(
        dryRun
          ? isFa
            ? 'پیش‌نمایش ایمن بدون تغییر انجام شد'
            : 'Dry-run preview completed'
          : isFa
          ? 'بازگردانی و حذف با موفقیت انجام شد'
          : 'Uninstall & factory reset completed',
        res.ok
      );
    } catch (e) {
      onToast(String(e), false);
    } finally {
      setBusy(false);
    }
  };

  const rows: { key: keyof UninstallOptions; titleFa: string; titleEn: string; descFa: string; descEn: string; danger?: boolean }[] = [
    {
      key: 'revert_ide_patches',
      titleFa: 'بازگردانی پچ‌های IDE (لوکیشن فیکسر، RTL فارسی، ایزولاسیون)',
      titleEn: 'Revert IDE patches (Location Fixer, Persian RTL, Isolation)',
      descFa: 'بکاپ فایل‌های اصلی IDE را برمی‌گرداند و چک‌سام product.json را بازسازی می‌کند.',
      descEn: 'Restores original IDE backups and recalculates product.json checksums.',
    },
    {
      key: 'remove_extensions',
      titleFa: 'حذف افزونه‌های نصب‌شده Antigravity Suite',
      titleEn: 'Remove bundled Antigravity Suite VSIX extensions',
      descFa: 'Account Switcher، Context Guard، Chats Studio، Phone Studio، Usage Meter و Turbo Optimizer را حذف می‌کند.',
      descEn: 'Removes all 6 bundled extensions from host and isolated profile directories.',
    },
    {
      key: 'remove_harness',
      titleFa: 'حذف پلاگین Gravity Harness Fix',
      titleEn: 'Remove Gravity Harness Fix plugin',
      descFa: 'پلاگین هارنس فیکس را از تمام پوشه‌های .gemini حذف می‌کند.',
      descEn: 'Removes gravity-harness-fix from all discovered .gemini roots.',
    },
    {
      key: 'remove_shortcuts',
      titleFa: 'پاک‌سازی میانبرهای دسکتاپ',
      titleEn: 'Clean Desktop shortcuts',
      descFa: 'میانبرهای ساخته‌شده توسط Antigravity Suite را حذف می‌کند.',
      descEn: 'Deletes Antigravity desktop shortcuts created by the suite.',
    },
    {
      key: 'reset_cache_and_region',
      titleFa: 'پاک‌سازی کش لاگین و ریجن IDE (بازگردانی کارخانه)',
      titleEn: 'Clear IDE auth & region cache (Factory Reset)',
      descFa: 'کش .gemini و AppData را پاک می‌کند تا IDE مانند نصب خام رفتار کند.',
      descEn: 'Clears cached IDE auth/region data for a completely fresh state.',
      danger: true,
    },
    {
      key: 'delete_profiles',
      titleFa: 'حذف کامل پوشه‌های پروفایل‌های ایزوله (پروفایل میزبان C:\\Gravity-3 محافظت می‌شود)',
      titleEn: 'Delete isolated profile folders (host C:\\Gravity-3 stays protected)',
      descFa: 'هشدار: تمام پروفایل‌های ایزوله از دیسک حذف می‌شوند!',
      descEn: 'Warning: permanently deletes isolated profile folders from disk!',
      danger: true,
    },
  ];

  return (
    <div className="max-w-3xl mx-auto space-y-5">
      <div className="surface-card rounded-2xl p-6 space-y-4">
        <div className="flex items-start gap-3">
          <div className="p-2.5 rounded-xl bg-rose-500/15 text-rose-500 border border-rose-500/30">
            <RotateCcw className="w-6 h-6" />
          </div>
          <div className="space-y-1">
            <h2 className="text-lg font-extrabold">
              {isFa ? 'حذف کامل و بازگردانی کارخانه (Native Rust Uninstaller v3.1.1)' : 'Antigravity Suite Uninstaller & Factory Reset v3.1.1'}
            </h2>
            <p className="text-xs text-slate-500 dark:text-slate-400">
              {isFa
                ? 'بازنویسی‌شده با Rust بدون نیاز به Python/Tkinter — قبل از اجرا می‌توانید پیش‌نمایش بدون تغییر (Dry Run) بگیرید.'
                : 'Native Rust uninstaller (zero Python/Tkinter) — run a safe Dry-Run preview before applying changes.'}
            </p>
          </div>
        </div>

        <div className="space-y-2.5">
          {rows.map((r) => (
            <label
              key={r.key}
              className={`flex items-start gap-3 p-3.5 rounded-xl border cursor-pointer transition ${
                r.danger
                  ? 'border-rose-500/30 bg-rose-500/5 hover:bg-rose-500/10'
                  : 'border-slate-200 dark:border-slate-800 hover:bg-slate-100/70 dark:hover:bg-slate-800/40'
              }`}
            >
              <input
                type="checkbox"
                checked={Boolean(opts[r.key])}
                onChange={(e) => setOpts({ ...opts, [r.key]: e.target.checked })}
                className="mt-1 accent-indigo-600 w-4 h-4"
              />
              <div className="space-y-0.5">
                <div className="text-sm font-bold flex items-center gap-1.5">
                  {r.danger && <ShieldAlert className="w-4 h-4 text-rose-500 shrink-0" />}
                  <span>{isFa ? r.titleFa : r.titleEn}</span>
                </div>
                <div className="text-xs text-slate-500 dark:text-slate-400">{isFa ? r.descFa : r.descEn}</div>
              </div>
            </label>
          ))}
        </div>

        <div className="flex flex-wrap items-center gap-3 pt-2">
          <button
            disabled={busy}
            onClick={() => void run(true)}
            className="px-4 py-2.5 rounded-xl text-xs font-bold border border-indigo-500/40 bg-indigo-500/10 text-indigo-600 dark:text-indigo-300 hover:bg-indigo-500/20 disabled:opacity-50"
          >
            {isFa ? 'پیش‌نمایش ایمن (بدون تغییر)' : 'Safe Preview (Dry Run)'}
          </button>
          <button
            disabled={busy}
            onClick={() => void run(false)}
            className="px-5 py-2.5 rounded-xl text-xs font-bold bg-rose-600 hover:bg-rose-500 text-white flex items-center gap-2 disabled:opacity-50"
          >
            <Trash2 className="w-4 h-4" />
            <span>{isFa ? 'اجرای حذف و بازگردانی' : 'Execute Uninstall / Reset'}</span>
          </button>
        </div>
      </div>

      {report && (
        <div className="surface-card rounded-2xl p-5 space-y-3">
          <div className="flex items-center gap-2 text-sm font-bold">
            {report.ok ? (
              <CheckCircle2 className="w-5 h-5 text-emerald-500" />
            ) : (
              <AlertTriangle className="w-5 h-5 text-amber-500" />
            )}
            <span>
              {report.dry_run
                ? isFa
                  ? 'نتیجه پیش‌نمایش ایمن (هیچ فایلی تغییر نکرد)'
                  : 'Dry-Run Preview Result (No files modified)'
                : isFa
                ? 'گزارش اجرای بازگردانی و حذف'
                : 'Uninstall Execution Report'}
            </span>
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2 text-xs">
            <div className="p-2.5 rounded-xl bg-slate-100 dark:bg-slate-800/70">
              <div className="text-slate-500">{isFa ? 'بکاپ بازیابی‌شده' : 'Restored Backups'}</div>
              <div className="text-base font-extrabold">{report.restored_backups}</div>
            </div>
            <div className="p-2.5 rounded-xl bg-slate-100 dark:bg-slate-800/70">
              <div className="text-slate-500">{isFa ? 'افزونه حذف‌شده' : 'Extensions Removed'}</div>
              <div className="text-base font-extrabold">{report.removed_extensions}</div>
            </div>
            <div className="p-2.5 rounded-xl bg-slate-100 dark:bg-slate-800/70">
              <div className="text-slate-500">{isFa ? 'ریشه هارنس' : 'Harness Roots'}</div>
              <div className="text-base font-extrabold">{report.removed_harness_roots}</div>
            </div>
            <div className="p-2.5 rounded-xl bg-slate-100 dark:bg-slate-800/70">
              <div className="text-slate-500">{isFa ? 'میانبر پاک‌شده' : 'Shortcuts Cleaned'}</div>
              <div className="text-base font-extrabold">{report.removed_shortcuts}</div>
            </div>
          </div>
          <pre dir="ltr" className="text-[11px] bg-slate-950 text-slate-200 p-3 rounded-xl max-h-56 overflow-auto font-mono">
            {report.logs.join('\n') || 'Done.'}
          </pre>
        </div>
      )}
    </div>
  );
}
