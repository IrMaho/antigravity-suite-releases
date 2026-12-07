<div align="center">

![Antigravity Suite Banner](assets/hero-banner.jpg)

# 🚀 Antigravity Suite v3.0.0 — مجموعه کامل و یکپارچه (ویندوز + لینوکس)

**بازنویسی ۱۰۰٪ بومی با Rust و رابط کاربری مدرن TypeScript — بدون Python، بدون Tkinter، نصف حجم قبلی، با ارتقای خودکار شورت‌کات‌ها، نمایش یکپارچه سهمیه ۵ ساعته/هفتگی و فارسی‌سازی بی‌نقص روی ویندوز و لینوکس!**

[![Download Latest Release](https://img.shields.io/badge/⬇️_دانلود_نسخه_جدید-v3.0.0-6366F1?style=for-the-badge)](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)
[![Platform](https://img.shields.io/badge/Windows_%26_Linux-.exe_%7C_.deb_%7C_.tar.gz-0078D6?style=for-the-badge)](#نصب-سریع-فقط-۴-بسته-کامل-و-بدون-سردرگمی)
[![Privacy](https://img.shields.io/badge/حریم_خصوصی-کاملاً_پاک_و_امن-10B981?style=for-the-badge)](#امنیت-و-حریم-خصوصی)

</div>

---

## ⚡ نصب سریع (فقط ۴ بسته کامل و بدون سردرگمی!)

> تمام ابزارهای مجموعه (`AntigravityManager`، `StorageRepair`، `Uninstaller`، `Location Fixer`، `Phone Mirror`، هر ۶ اکستنشن VSIX، راست‌چین فارسی، هارنس فیکس و دستیار کروم `QR → SMS`) **به‌صورت یکجا داخل همین بسته‌ها قرار دارند**؛ کافیست فقط ۱ فایل متناسب با سیستم خودتان را دانلود کنید:

| سیستم‌عامل | فایل پیشنهادی | حجم | روش نصب |
| :--- | :--- | :---: | :--- |
| **ویندوز ۱۰ و ۱۱ (نصاب ۱-کلیکی — پیشنهادی)** | **[`AntigravitySuite-Setup-v3.0.0.exe`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.0.0/AntigravitySuite-Setup-v3.0.0.exe)** | ~34 MB | اجرا ← `Next` ← `Install` (شورت‌کات‌ها و اکستنشن‌های نسخه قبلی خودکار آپدیت می‌شوند) |
| **ویندوز (نسخه پرتابل بدون نصب)** | **[`AntigravitySuite-v3.0.0-windows-x64.zip`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.0.0/AntigravitySuite-v3.0.0-windows-x64.zip)** | ~43 MB | استخراج فایل ZIP و اجرای مستقیم `AntigravityManager.exe` |
| **لینوکس (Ubuntu / Debian / Mint — پیشنهادی)** | **[`antigravity-suite_3.0.0_amd64.deb`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.0.0/antigravity-suite_3.0.0_amd64.deb)** | ~28 MB | `sudo apt install ./antigravity-suite_3.0.0_amd64.deb` |
| **لینوکس (Arch / Fedora / سایر توزیع‌ها)** | **[`AntigravitySuite-v3.0.0-linux-x86_64.tar.gz`](https://github.com/IrMaho/antigravity-suite-releases/releases/download/v3.0.0/AntigravitySuite-v3.0.0-linux-x86_64.tar.gz)** | ~34 MB | `tar -xzf AntigravitySuite-v3.0.0-linux-x86_64.tar.gz && cd AntigravitySuite-v3.0.0-linux-x86_64 && ./install.sh` |

---

### ✨ تازه‌های انقلابی نسخه `v3.0.0` (بازنویسی کامل Rust + TypeScript)

- **🦀 بازنویسی ۱۰۰٪ هسته با Rust + رابط کاربری مدرن TypeScript:**
  - حذف کامل Python و Tkinter — **پایان همیشگی خطای `No module named 'tkinter'`** در `AntigravityManager`، `AntigravityStorageRepair` و `AntigravitySuite-Uninstaller`.
  - سرعت اجرای برق‌آسا، مصرف رم ناچیز و کاهش ~۵۰٪ حجم نصاب نسبت به `v2.9.1` (`34.2 MB` در برابر `64.1 MB`).
  - رابط کاربری مدرن با سوییچ لحظه‌ای **تم تیره / روشن** و **زبان فارسی (RTL) / انگلیسی (LTR)**.
- **🔄 ارتقای کاملاً خودکار برای کاربران نسخه‌های قبلی (`v2.x` ← `v3.0.0`):**
  - تبدیل خودکار شورت‌کات‌های قدیمی پایتون کاربران روی **دسکتاپ** و **منوی استارت/اپلیکیشن** به باینری بومی Rust (`--migrate-shortcuts`) بدون هیچ تغییری در اکانت‌ها یا پروفایل‌های شما.
  - پاکسازی خودکار فایل‌های منسوخ پایتون/تکینتر در پوشه نصب و نصب/به‌روزرسانی خودکار هر ۶ اکستنشن IDE، راست‌چین فارسی و اصلاحات ایزولاسیون.
- **🇮🇷 رفع ۱۰۰٪ مشکل حروف فارسی در لینوکس (تست‌شده روی اوبونتو):**
  - فونت آفلاین **وزیرمتن (Vazirmatn)** مستقیماً داخل خود باینری تعبیه شده است (بدون نیاز به اینترنت یا فونت سیستمی).
  - رندر کاملاً بومی `dir="rtl"` بدون هیچ‌گونه حروف جدا یا برعکس روی لینوکس و ویندوز.
- **📊 نمایش یکپارچه و کاملاً دقیق لیمیت‌های ۵ ساعته و هفتگی (در اپ دسکتاپ + نوار وضعیت و سایدبار IDE):**
  - استعلام هم‌زمان از هر دو سرویس رسمی گوگل (`aicode.googleapis.com` + `daily-cloudcode-pa.googleapis.com`) با فیل‌اوور خودکار چندپراکسی.
  - تفکیک واقعی سهمیه **Gemini** (۵ ساعته + هفتگی) و **Claude / GPT** (۵ ساعته + هفتگی) با تایمر زنده ریست، رفع کامل نمایش ثابت `[100% · N/A]` و تشخیص دقیق `403 Validation Required`.
- **🔀 فیکس اساسی سوئیچ اکانت و ایزوله‌سازی پروفایل‌ها:**
  - یکپارچه‌سازی تمامی عملیات سوئیچ و اجرای پنجره جدا روی باینری بومی Rust و همراه با اکستنشن `antigravity-account-switcher` دارای دستیار `Google QR → SMS Helper v2.0`.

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

**[⬇️ دانلود مستقیم Antigravity Suite v3.0.0 برای ویندوز و لینوکس](https://github.com/IrMaho/antigravity-suite-releases/releases/latest)**

</div>
