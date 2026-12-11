<div align="center">

![Antigravity Suite Banner](assets/hero-banner.jpg)

# 🚀 Antigravity Suite v3.1.2 — کاهش واقعی مصرف توکن و محافظ هوشمند کش داغ

**هسته ۱۰۰٪ بومی Rust + TypeScript برای ویندوز و لینوکس (صفر Python / صفر Tkinter) — همراه با نجات کش داغ پیش از انقضا (`Pre-TTL Warm-Cache /compact`)، کلمپ هوشمند خواندن فایل (`200L/18KB`)، Auto-Compact لحظه‌ای با هوک `Stop` و محافظت کامل از Prefix Cache!**

[![Download Latest Release](https://img.shields.io/badge/⬇️_دانلود_نسخه_جدید-v3.1.2-6366F1?style=for-the-badge)](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)
[![Platform](https://img.shields.io/badge/Windows_%26_Linux-.exe_%7C_.deb_%7C_.tar.gz-0078D6?style=for-the-badge)](#نصب-سریع-فقط-۴-بسته-کامل-و-بدون-سردرگمی)
[![Open-Source Uninstaller](https://img.shields.io/badge/Uninstaller_Source-Open_Source_Rust-10B981?style=for-the-badge)](uninstaller-src/)

</div>

---

## ⚡ نصب سریع (فقط ۴ بسته کامل و بدون سردرگمی!)

> تمام ابزارهای مجموعه (`AntigravityManager`، `StorageRepair`، `Uninstaller`، `antigravity-guard`، `antigravity-turbo`، `Location Fixer`، `Phone Mirror`، هر ۶ اکستنشن VSIX، راست‌چین فارسی، هارنس فیکس و دستیار کروم `QR → SMS`) **به‌صورت یکجا داخل همین بسته‌ها قرار دارند**؛ کافیست فقط ۱ فایل متناسب با سیستم خودتان را دانلود کنید:

| سیستم‌عامل | فایل پیشنهادی | حجم | روش نصب |
| :--- | :--- | :---: | :--- |
| **ویندوز ۱۰ و ۱۱ (نصاب ۱-کلیکی — پیشنهادی)** | **[`AntigravitySuite-Setup-v3.1.2.exe`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.2/AntigravitySuite-Setup-v3.1.2.exe)** | ~35.9 MB | اجرا ← `Next` ← `Install` (شورت‌کات‌ها، هارنس و اکستنشن‌های نسخه قبلی خودکار آپدیت می‌شوند) |
| **ویندوز (نسخه پرتابل بدون نصب)** | **[`AntigravitySuite-v3.1.2-windows-x64.zip`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.2/AntigravitySuite-v3.1.2-windows-x64.zip)** | ~50.5 MB | استخراج فایل ZIP و اجرای مستقیم `AntigravityManager.exe` |
| **لینوکس (Ubuntu / Debian / Mint — پیشنهادی)** | **[`antigravity-suite_3.1.2_amd64.deb`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.2/antigravity-suite_3.1.2_amd64.deb)** | ~33.8 MB | `sudo apt install ./antigravity-suite_3.1.2_amd64.deb` |
| **لینوکس (Arch / Fedora / سایر توزیع‌ها)** | **[`AntigravitySuite-v3.1.2-linux-x86_64.tar.gz`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.1.2/AntigravitySuite-v3.1.2-linux-x86_64.tar.gz)** | ~41.2 MB | `tar -xzf AntigravitySuite-v3.1.2-linux-x86_64.tar.gz && cd AntigravitySuite-v3.1.2-linux-x86_64 && ./install.sh` |

---

### 🔥 ویژگی‌های کلیدی نسخه `v3.1.2` — کاهش واقعی و محسوس مصرف توکن

- **⚡ نجات کش داغ پیش از انقضا (`Pre-TTL Warm-Cache /compact Rescue`):**
  - وقتی سشن بالای `60K` توکن باشد و حدود `3.5` دقیقه بیکار بمانی (کمتر از `90` ثانیه مانده به انقضای TTL ۵ دقیقه‌ای کش ضمنی)، سیستم **فقط ۱ بار و روی همان کش داغ** دستور `/compact` را اجرا می‌کند و حجم کانتکست را به `~18K` می‌آورد — پس بعد از بازگشت از استراحت، به‌جای پرداخت کامل توکن‌های خام، تا **۹۰٪ در هزینه بازسازی کش صرفه‌جویی** می‌شود!
- **🗜️ Auto-Compact لحظه‌ای در `95K` با هوک بومی `Stop`:**
  - هوک فوق‌سریع `antigravity-guard --event Stop` (`~19ms`) به محض اتمام پاسخ ایجنت به اکستنشن اطلاع می‌دهد و در سکوت `4` ثانیه‌ای (با حفظ کامل **Draft Protection** برای محافظت از متن تایپ‌شده کاربر) `/compact` را ارسال می‌کند؛ همراه با دکمه یک‌کلیک هشدار در نوار وضعیت.
- **🛡️ کلمپ هوشمند خواندن فایل (`200L / 18KB`) و سپر ضدبمب لاگ (`LOG BOMB`):**
  - خواندن‌های هدفمند زیر `220` خط کاملاً بدون مزاحمت عبور می‌کنند، اما دامپ‌های سنگین و بدون بازه به‌صورت خودکار روی `200` خط / `18KB` محدود می‌شوند (**کاهش ۶۳٪ تا ۷۸٪ مصرف توکن خواندن فایل**) و خواندن خام فایل‌های حجیم `transcript.jsonl` / `output.txt` مسدود می‌شود.
  - سقف هشدارهای استاتیک و سازگار با Prefix Cache (`Cache-Guardian`) روی **`95K / 135K / 180K`** تنظیم شد تا کانتکست هرگز وارد ناحیه پرهزینه `250K–450K` نشود.
- **🧊 محافظت کامل از Prefix Cache (صفر ریکانکت MCP در ریلود):**
  - نوشتن‌های غیرضروری روی `mcp_config.json`، `AGENTS.md` و `hooks.json` به‌طور کامل حذف شد (`0` تغییر `mtime` هنگام ریلود پنجره) تا کش پیشوند هرگز به‌خاطر ریکانکت MCP یا بازنویسی قوانین نشکند.
- **🦀 هسته یکپارچه Rust + پاریتی کامل Turbo v4.1:**
  - **Smart Anchor Relocation (`±30L`)** هم در هسته Rust و هم در JS fallback، پشتیبانی بومی PowerShell در `turbo cmd`، و پروفایل **Balanced Hybrid Diet** برای ترکیب بهینه ابزارهای بومی و `antigravity-turbo` + ساب‌ایجنت‌های سریع Flash.

### ✨ سایر امکانات یکپارچه سری `v3.1.x`

- **🚀 پچ‌های کامل ایزولاسیون، مرورگر OAuth و توقف ریدانلود `agy` در Rust (`Launch IDE`).**
- **🛡️ آن‌اینستالر کاملاً اوپن‌سورس Rust ([`uninstaller-src/`](uninstaller-src/))** با گارد ضد-Junction و محافظت مطلق از پوشه‌های کاربری و میزبان.
- **📱 دستیار کروم تغییر QR به پیامک گوگل (`Google QR → SMS Helper v2.0`)** + **نمایشگر زنده گوشی (`Phone Studio`)**.
- **🔑 پایش دقیق سهمیه ۵ ساعته و هفتگی (`Gemini` و `Claude`)** با Failover خودکار پروکسی و تشخیص دقیق اکانت‌های منقضی.
- **🧹 بهینه‌ساز دیسک (`--optimize-disk`)، همگام‌سازی سشن‌ها، فارسی‌سازی RTL آفلاین با فونت وزیرمتن (Vazirmatn) و هر ۶ اکستنشن VSIX.**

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

**[⬇️ دانلود مستقیم Antigravity Suite v3.1.2 برای ویندوز و لینوکس](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)** · **[🔍 بررسی کد بازمتن Uninstaller](uninstaller-src/)**

</div>
