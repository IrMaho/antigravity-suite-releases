<div align="center">

![Antigravity Suite Banner](assets/hero-banner.jpg)

# 🚀 Antigravity Suite v3.1.3 — پایداری مطلق کش پیشوند (Prefix Cache)، لانچ زیر ۱ ثانیه بدون پرشدن هارد و مدیریت هوشمند اکانت‌ها

**هسته ۱۰۰٪ بومی Rust + TypeScript برای ویندوز و لینوکس (صفر Python / صفر Tkinter) — همراه با رفع کامل ۷ عامل پنهان پریدن Prefix Cache، کالیبراسیون دقیق نجات کش داغ روی `155` ثانیه، غیرفعال‌سازی پیش‌فرض `turbo-kernel` برای حذف توکن‌سوزی، لانچ فوری IDE با Hardlink صفر بایتی، مسیریابی هوشمند مرورگر برای وریفای و قابلیت مخفی‌سازی اکانت‌ها!**

[![Download Latest Release](https://img.shields.io/badge/⬇️_دانلود_نسخه_جدید-v3.1.3-6366F1?style=for-the-badge)](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)
[![Platform](https://img.shields.io/badge/Windows_%26_Linux-.exe_%7C_.deb_%7C_.tar.gz-0078D6?style=for-the-badge)](#نصب-سریع-فقط-۴-بسته-کامل-و-بدون-سردرگمی)
[![Open-Source Uninstaller](https://img.shields.io/badge/Uninstaller_Source-Open_Source_Rust-10B981?style=for-the-badge)](uninstaller-src/)

</div>

---

## ⚡ نصب سریع (فقط ۴ بسته کامل و بدون سردرگمی!)

> تمام ابزارهای مجموعه (`AntigravityManager`، `StorageRepair`، `Uninstaller`، `antigravity-guard`، `antigravity-turbo`، `Location Fixer`، `Phone Mirror`، هر ۶ اکستنشن VSIX، راست‌چین فارسی، هارنس فیکس و دستیار کروم `QR → SMS`) **به‌صورت یکجا داخل همین بسته‌ها قرار دارند**؛ کافیست فقط ۱ فایل متناسب با سیستم خودتان را دانلود کنید:

| سیستم‌عامل | فایل پیشنهادی | حجم | روش نصب |
| :--- | :--- | :---: | :--- |
| **ویندوز ۱۰ و ۱۱ (نصاب ۱-کلیکی — پیشنهادی)** | **[`AntigravitySuite-Setup-v3.1.3.exe`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.3/AntigravitySuite-Setup-v3.1.3.exe)** | ~35.9 MB | اجرا ← `Next` ← `Install` (شورت‌کات‌ها، هارنس و اکستنشن‌های نسخه قبلی خودکار آپدیت می‌شوند) |
| **ویندوز (نسخه پرتابل بدون نصب)** | **[`AntigravitySuite-v3.1.3-windows-x64.zip`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.3/AntigravitySuite-v3.1.3-windows-x64.zip)** | ~50.6 MB | استخراج فایل ZIP و اجرای مستقیم `AntigravityManager.exe` |
| **لینوکس (Ubuntu / Debian / Mint — پیشنهادی)** | **[`antigravity-suite_3.1.3_amd64.deb`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.3/antigravity-suite_3.1.3_amd64.deb)** | ~33.9 MB | `sudo apt install ./antigravity-suite_3.1.3_amd64.deb` |
| **لینوکس (Arch / Fedora / سایر توزیع‌ها)** | **[`AntigravitySuite-v3.1.3-linux-x86_64.tar.gz`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.3/AntigravitySuite-v3.1.3-linux-x86_64.tar.gz)** | ~41.5 MB | `tar -xzf AntigravitySuite-v3.1.3-linux-x86_64.tar.gz && cd AntigravitySuite-v3.1.3-linux-x86_64 && ./install.sh` |

---

### 🔥 تازه‌ها و اصلاحات کلیدی نسخه `v3.1.3`

- **🧊 محافظت کامل از Prefix Cache و کالیبراسیون واقعی نجات کش داغ (بر اساس تحلیل `6,414` نوبت واقعی):**
  - **صفر تغییر `mtime` روی پروفایل زنده (`0 / 8`):** حذف کامل بازنویسی‌های بی‌مورد روی `AGENTS.md`، `hooks.json`، `mcp_config.json`، `config.json` و `settings.json`؛ هنگام اجرای پروفایلِ در حال اجرا، تنظیمات/هارنس دستکاری نمی‌شوند تا کش داغ سشن هرگز نپرد.
  - **کالیبراسیون دقیق `Pre-TTL Warm-Cache Rescue`:** بر اساس لبه واقعی افت کش روی `180` ثانیه، زمان نجات کش داغ از `210s` به **`155` ثانیه (2m35s)** منتقل شد (`preTtlRemainingSec = 145`؛ زمانی که ۹۲٪ کش هنوز داغ است) و کف ایمنی روی `85s` بسته شد تا پس از سرد شدن کش (`/compact` کور پس از `215s`) دیگر توکن اضافه نسوزد.
  - **رفع ریست کاذب شمارنده روی متن `"CHECKPOINT"`:** تشخیص دقیق JSON (`type === "CHECKPOINT"`) در `antigravity-guard` و اکستنشن‌ها تا حضور کلمه `CHECKPOINT` داخل خروجی ابزارها شمارنده کانتکست را صفر نکند.
  - **توقف کامل توکن‌سوزی `turbo-kernel` روی اکانت‌های جدید:** پروفایل‌های جدید با حالت **Native-First Diet** (`turbo-kernel` به‌طور پیش‌فرض `disabled: true` + `Auto-Compact 95K` فعال از لحظه اول) ساخته می‌شوند + حذف خودکار BOM از `mcp_config.json`.
- **⚡ لانچ زیر ۱ ثانیه + همگام‌سازی چت بدون پرشدن هارد و بدون نصفه‌شدن پیام‌ها:**
  - رفع کامل قفل‌شدن دکمه‌های `اجرای IDE` و `New Window` و جلوگیری از تکرار کپی‌های چند ده گیگابایتی روی SSD!
  - چت فعال (`active_conv_id`) و فایل‌های دارای `-wal` زنده با `VACUUM INTO` به‌صورت اتمیک و کامل (۱۰۰٪ پیام‌ها بدون سانسور/حذف) سینک می‌شوند؛ اما تمام چت‌های آرشیوی با **NTFS Hardlink صفر بایتی** (`same_physical_file`) و با سقف بودجه زمانی سخت **`2.5` ثانیه** همگام‌سازی می‌شوند.
- **🔐 رفع خطای کاذب «خروج خورده / نیاز به لاگین» + قابلیت مخفی‌سازی اکانت‌ها (`Hide / Unhide`):**
  - تشخیص دقیق توکن بومی **Antigravity 2.0 / Jetski** روی پروفایل‌هایی که لاگین هستند ولی `state.vscdb` کهنه داشتند.
  - اضافه شدن دکمه مخفی‌سازی / بازگردانی اکانت‌ها (دائمی در `settings.json`) هم در Manager و هم در اکستنشن Account Switcher.
- **🌐 بازگشت دکمه وریفای `403` + مسیریابی هوشمند پروفایل مرورگر (`Chrome / Edge / Brave`):**
  - انتخاب کاربر برای باز شدن لینک وریفای در: **پروفایل مرورگرِ متصل به ایمیل همان اکانت**، **آخرین پنجره فعال مرورگر**، یا **پروفایل انتخابی دلخواه** (خداحافظی با باز شدن در تب رندوم!).
- **⚡ سوییچ آنی چت فعال (`<300ms`) در اکستنشن‌های مصرف و کانتکست:**
  - تشخیص فوری تغییر چت در `Usage Meter`، `Context Guard`، `Turbo Optimizer` و `Chats Studio` بدون نیاز به ارسال چند پیام.

### ✨ سایر امکانات یکپارچه سری `v3.1.x`

- **🛡️ آن‌اینستالر کاملاً اوپن‌سورس Rust ([`uninstaller-src/`](uninstaller-src/))** با گارد ضد-Junction و محافظت مطلق از پوشه‌های کاربری و `C:\Gravity-3`.
- **📱 دستیار کروم تغییر QR به پیامک گوگل (`Google QR → SMS Helper v2.0`)** + **نمایشگر زنده گوشی (`Phone Studio`)**.
- **🔑 پایش دقیق سهمیه ۵ ساعته و هفتگی (`Gemini` و `Claude`)** با Failover خودکار پروکسی.
- **🧹 بهینه‌ساز دیسک (`--optimize-disk`)، فارسی‌سازی RTL آفلاین با فونت وزیرمتن (Vazirmatn) و هر ۶ اکستنشن VSIX.**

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

**[⬇️ دانلود مستقیم Antigravity Suite v3.1.3 برای ویندوز و لینوکس](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)** · **[🔍 بررسی کد بازمتن Uninstaller](uninstaller-src/)**

</div>
