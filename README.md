<div align="center">

![Antigravity Suite Banner](assets/hero-banner.jpg)

# 🚀 Antigravity Suite v3.1.0 — هارنس بومی ضدتوکن‌سوزی، Auto-Compact و دستیار QR → SMS

**هسته ۱۰۰٪ بومی Rust + TypeScript برای ویندوز و لینوکس (صفر Python / صفر Tkinter) — با محافظ بومی `antigravity-guard`، Auto-Compact هوشمند در `95K` توکن، `turbo-kernel` گزینشی، دستیار `Google QR → SMS Helper v2.0` و تشخیص دقیق اکانت‌های منقضی/لغوشده!**

[![Download Latest Release](https://img.shields.io/badge/⬇️_دانلود_نسخه_جدید-v3.1.0-6366F1?style=for-the-badge)](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)
[![Platform](https://img.shields.io/badge/Windows_%26_Linux-.exe_%7C_.deb_%7C_.tar.gz-0078D6?style=for-the-badge)](#نصب-سریع-فقط-۴-بسته-کامل-و-بدون-سردرگمی)
[![Privacy](https://img.shields.io/badge/حریم_خصوصی-کاملاً_پاک_و_امن-10B981?style=for-the-badge)](#امنیت-و-حریم-خصوصی)

</div>

---

## ⚡ نصب سریع (فقط ۴ بسته کامل و بدون سردرگمی!)

> تمام ابزارهای مجموعه (`AntigravityManager`، `StorageRepair`، `Uninstaller`، `antigravity-guard`، `antigravity-turbo`، `Location Fixer`، `Phone Mirror`، هر ۶ اکستنشن VSIX، راست‌چین فارسی، هارنس فیکس و دستیار کروم `QR → SMS`) **به‌صورت یکجا داخل همین بسته‌ها قرار دارند**؛ کافیست فقط ۱ فایل متناسب با سیستم خودتان را دانلود کنید:

| سیستم‌عامل | فایل پیشنهادی | حجم | روش نصب |
| :--- | :--- | :---: | :--- |
| **ویندوز ۱۰ و ۱۱ (نصاب ۱-کلیکی — پیشنهادی)** | **[`AntigravitySuite-Setup-v3.1.0.exe`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.0/AntigravitySuite-Setup-v3.1.0.exe)** | ~35.7 MB | اجرا ← `Next` ← `Install` (شورت‌کات‌ها، هارنس و اکستنشن‌های نسخه قبلی خودکار آپدیت می‌شوند) |
| **ویندوز (نسخه پرتابل بدون نصب)** | **[`AntigravitySuite-v3.1.0-windows-x64.zip`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.0/AntigravitySuite-v3.1.0-windows-x64.zip)** | ~49.5 MB | استخراج فایل ZIP و اجرای مستقیم `AntigravityManager.exe` |
| **لینوکس (Ubuntu / Debian / Mint — پیشنهادی)** | **[`antigravity-suite_3.1.0_amd64.deb`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.0/antigravity-suite_3.1.0_amd64.deb)** | ~36.7 MB | `sudo apt install ./antigravity-suite_3.1.0_amd64.deb` |
| **لینوکس (Arch / Fedora / سایر توزیع‌ها)** | **[`AntigravitySuite-v3.1.0-linux-x86_64.tar.gz`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.0/AntigravitySuite-v3.1.0-linux-x86_64.tar.gz)** | ~40.2 MB | `tar -xzf AntigravitySuite-v3.1.0-linux-x86_64.tar.gz && cd AntigravitySuite-v3.1.0-linux-x86_64 && ./install.sh` |

---

### ✨ تازه‌های نسخه `v3.1.0`

- **🛡️ هارنس بومی ضدباگ و کم‌مصرف (`antigravity-guard` + `turbo-efficiency`):**
  - آزادی کامل ابزارهای بومی IDE (`read_file`، `edit_file`، `write_file`) بدون کوچک‌کردن مخفی رنج‌ها یا محدودیت ویرایش ۶۰ خطی.
  - مسدودسازی خودکار **خواندن‌های تکراری بدون تغییر (`UNCHANGED`)** در مرز واقعی ۸۰۰ خط / ۴۶KB، **تکرار کورکورانه ویرایش پس از خطا**، **حلقه‌های `manage_task(status)`**، **تداخل هم‌زمان ساب‌ایجنت‌ها**، **خطاهای نقل‌قول چندخطی**، و **دامپ فایل‌های سنگین با `cat`**، همراه با حفاظت کامل پروفایل میزبان (`C:\Gravity-3`) و هشدارهای `Cache-Guardian` (`115K/160K/220K`).
  - استفاده گزینشی و هدفمند از `antigravity-turbo` فقط برای کارهای پربازده (`cmd` جهت فشرده‌سازی لاگ بیلد/تست، `skeleton`/`impact`/`locate`، `factsheet` و سندباکس QuickJS `code`) با سقف سخت `9.2 KB`.
- **🗜️ Auto-Compact هوشمند + آرشیو FTS5 (`antigravity-turbo-optimizer`):**
  - ارسال خودکار `/compact` در آستانه `95K` توکن با ریست دقیق پس از `CHECKPOINT` (ضد کامپکت تکراری) و گارد ۱۲ ثانیه‌ای تایپ کاربر در ویندوز.
- **📱 دستیار تغییر QR به پیامک گوگل (`Google QR → SMS Helper v2.0`):**
  - ادغام کامل در رابط دسکتاپ (`QrVerifyModal`)، اکستنشن IDE و بسته‌های ویندوز/لینوکس.
- **🔑 تشخیص دقیق اکانت‌های منقضی/لغوشده و سهمیه دقیق‌تر (`oauth.rs`):**
  - تشخیص کامل `invalid_grant` / `invalid_rapt` / `signedOut` و حذف باکت‌های مصنوعی `100%` سرویس AICode در حضور سهمیه زنده CloudCode PA.
- **🧹 بهینه‌ساز دیسک و همگام‌سازی سشن‌ها (`disk_optimizer.rs` + `sessions.rs`):**
  - حذف فایل‌های تکراری و پاکسازی کش بدون حذف گفتگوهای یکتا، و همگام‌سازی خودکار سشن‌ها.
- **🦀 تمام مزیت‌های هسته `v3.0+`:** صفر Python / Tkinter، ارتقای خودکار شورت‌کات‌ها (`--migrate-shortcuts`)، فارسی‌سازی RTL آفلاین با فونت وزیرمتن (Vazirmatn) روی لینوکس و ویندوز، و نصب خودکار هر ۶ اکستنشن VSIX.

---

## 📸 تصاویر محیط برنامه

<div align="center">

### محیط مدیریت چند اکانت و نصاب یکپارچه
![Antigravity Suite Showcase](assets/suite-showcase.jpg)

### محیط برنامه فیکس لوکیشن
![Antigravity Location Fixer](assets/location-fixer-screenshot.jpg)

</div>

---

## 🔐 امنیت و حریم خصوصی

- این مجموعه کاملاً پاک ساخته شده و **هیچ سشن تلگرام، حساب گوگل، رمز عبور یا اطلاعات شخصی** در آن وجود ندارد.
- فایل اعتبارسنجی **`SHA256SUMS.txt`** برای بررسی صحت هر ۴ بسته نصبی در صفحه ریلیز قرار دارد.

---

<div align="center">

### 📥 آماده شروع هستید؟

**[⬇️ دانلود مستقیم Antigravity Suite v3.1.0 برای ویندوز و لینوکس](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)**

</div>
