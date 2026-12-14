<div align="center">

![Antigravity Suite Banner](assets/hero-banner.jpg)

# 🚀 Antigravity Suite v3.1.5 — سازگاری کامل با Antigravity 2.40.0 و Antigravity IDE 2.10.0 + حالت پرتابل واقعی (True Portable Mode)

**هسته ۱۰۰٪ بومی Rust + TypeScript برای ویندوز و لینوکس (صفر Python / صفر Tkinter) — پشتیبانی کامل از نسخه‌های جدید (`Desktop 2.40.0` و `IDE 2.10.0`)، نسخه‌های فعلی (`2.34.0` / `2.9.0`) و نسخه‌های قبلی (`v1.x`) همراه با آنلاک Location Fixer `disp32+disp8+ARM64`، آنتی‌آپدیت `app.asar`، قفل چک‌سام `agy.exe`، حالت پرتابل واقعی با جابه‌جایی خودکار پروفایل‌ها و محافظت کامل Prefix Cache!**

[![Download Latest Release](https://img.shields.io/badge/⬇️_دانلود_نسخه_جدید-v3.1.5-6366F1?style=for-the-badge)](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)
[![Platform](https://img.shields.io/badge/Windows_%26_Linux-.exe_%7C_.deb_%7C_.tar.gz-0078D6?style=for-the-badge)](#نصب-سریع-فقط-۴-بسته-کامل-و-بدون-سردرگمی)
[![Open-Source Uninstaller](https://img.shields.io/badge/Uninstaller_Source-Open_Source_Rust-10B981?style=for-the-badge)](uninstaller-src/)

</div>

---

## ⚡ نصب سریع (فقط ۴ بسته کامل و بدون سردرگمی!)

> تمام ابزارهای مجموعه (`AntigravityManager`، `StorageRepair`، `Uninstaller`، `antigravity-guard`، `antigravity-turbo`، `Location Fixer`، `Phone Mirror`، هر ۶ اکستنشن VSIX، راست‌چین فارسی، هارنس فیکس و دستیار کروم `QR → SMS`) **به‌صورت یکجا داخل همین بسته‌ها قرار دارند**؛ کافیست فقط ۱ فایل متناسب با سیستم خودتان را دانلود کنید:

| سیستم‌عامل | فایل پیشنهادی | حجم | روش نصب |
| :--- | :--- | :---: | :--- |
| **ویندوز ۱۰ و ۱۱ (نصاب ۱-کلیکی — پیشنهادی)** | **[`AntigravitySuite-Setup-v3.1.5.exe`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.5/AntigravitySuite-Setup-v3.1.5.exe)** | ~26.9 MB | اجرا ← `Next` ← `Install` (شورت‌کات‌ها، هارنس و اکستنشن‌های نسخه قبلی خودکار آپدیت می‌شوند) |
| **ویندوز (نسخه پرتابل واقعی — بدون نصب)** | **[`AntigravitySuite-v3.1.5-windows-x64.zip`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.5/AntigravitySuite-v3.1.5-windows-x64.zip)** | ~41.2 MB | استخراج فایل ZIP و اجرای `AntigravityManager.exe` (پروفایل‌ها و تنظیمات در کنار خود پوشه!) |
| **لینوکس (Ubuntu / Debian / Mint — پیشنهادی)** | **[`antigravity-suite_3.1.5_amd64.deb`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.5/antigravity-suite_3.1.5_amd64.deb)** | ~34.0 MB | `sudo apt install ./antigravity-suite_3.1.5_amd64.deb` |
| **لینوکس (Arch / Fedora / سایر توزیع‌ها)** | **[`AntigravitySuite-v3.1.5-linux-x86_64.tar.gz`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.5/AntigravitySuite-v3.1.5-linux-x86_64.tar.gz)** | ~41.4 MB | `tar -xzf AntigravitySuite-v3.1.5-linux-x86_64.tar.gz && cd AntigravitySuite-v3.1.5-linux-x86_64 && ./install.sh` |

---

### 🔥 تازه‌ها و اصلاحات کلیدی نسخه `v3.1.5`

- **🔓 سازگاری ۱۰۰٪ با `Antigravity Desktop 2.40.0` و `Antigravity IDE 2.10.0` (در کنار نسخه‌های قبلی):**
  - اضافه شدن الگوی `x64 disp32` در `Location Fixer`، هسته Rust و `Account Switcher` برای آنلاک کامل `language_server.exe` و `agy.exe` در بیلدهای `2.40.0+` + پشتیبانی `disp8` و `ARM64` + آنلاک خودکار پیش از اجرای دسکتاپ.
  - آپدیت پچ `app.asar` برای امضای جدید `initAutoUpdater` (`installingUpdate = false;`) بدون تغییر طول بایت + رفع باگ false-positive روی `level: false`.
  - قفل هوشمند و مستقل از minify برای `isChannelChanged` و **`isSameVersionRebuild`** در `IDE 2.9/2.10+` (جلوگیری از دانلود مجدد و بازنویسی `agy.exe` پچ‌شده) + گارد دانلود `AGY_DL_GUARD_V2`.
  - پچ غیرمخرب `V5` برای OAuth مرورگر با حفظ کامل `resolveInterceptedAuthTarget` + فارسی‌سازی هر دو Webview CSP + پشتیبانی کامل `.antigravity-ide/extensions` و `language_server.exe` در `Turbo Optimizer`.
- **🎒 حالت پرتابل واقعی (**True Portable Mode**):**
  - با وجود `portable.flag` کنار `AntigravityManager.exe`، تمام تنظیمات (`./data/manager`)، پروفایل‌های ایزوله (`./profiles`) و اپ‌های اختیاری (`./apps`) داخل همان پوشه قرار می‌گیرند و هنگام جابه‌جایی به درایو یا سیستم دیگر خودکار بازتنظیم (Auto-Relocate) می‌شوند + **نمایش هم‌زمان و فیلتر اختصاصی `🎒 پرتابل` / `💻 غیرپرتابل`** در Account Switcher.

### ✨ امکانات یکپارچه سری `v3.1.x`

- **🧊 محافظت کامل Prefix Cache** (`0/8` تغییر `mtime` روی پروفایل زنده، نجات کش داغ روی `155s`، حالت Native-First با `Auto-Compact 95K`).
- **⚡ لانچ زیر ۱ ثانیه + همگام‌سازی چت با Hardlink صفر بایتی** + رفع خطای کاذب «خروج خورده» روی Jetski + **مخفی‌سازی اکانت‌ها (`Hide / Unhide`)**.
- **🌐 دکمه وریفای `403` + مسیریابی هوشمند پروفایل مرورگر** + **دستیار کروم `Google QR → SMS Helper v2.0`** + **Phone Studio**.
- **🛡️ آن‌اینستالر کاملاً اوپن‌سورس Rust ([`uninstaller-src/`](uninstaller-src/))** با گارد ضد-Junction و محافظت مطلق از پوشه‌های کاربری و `C:\Gravity-3`.
- **🔑 پایش دقیق سهمیه ۵ ساعته و هفتگی (`Gemini` و `Claude`)** + **فارسی‌سازی RTL آفلاین با فونت وزیرمتن (Vazirmatn) و هر ۶ اکستنشن VSIX.**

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

**[⬇️ دانلود مستقیم Antigravity Suite v3.1.5 برای ویندوز و لینوکس](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)** · **[🔍 بررسی کد بازمتن Uninstaller](uninstaller-src/)**

</div>
