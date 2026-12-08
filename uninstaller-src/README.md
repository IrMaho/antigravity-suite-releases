# Antigravity Suite Uninstaller (Open-Source Native Rust)

این پوشه شامل سورس کامل و بازمتن آن‌اینستالر جدید **Antigravity Suite v3.1.1+** به زبان Rust است تا تمام کاربران و توسعه‌دهندگان بتوانند عملکرد حذف و بازگردانی آن را به‌صورت شفاف بررسی، کامپایل و تست کنند.

## چرا آن‌اینستالر قدیمی v2.x حذف و بازنویسی شد؟

در نسخه‌های قدیمی مبتنی بر Python (`v2.0.0` تا `v2.9.1`)، فایل مستقل `AntigravitySuite-Uninstaller.exe` هنگام اجرا، مسیر پوشه کنار خود فایل اجرایی (`os.path.dirname(sys.executable)`) را به عنوان پوشه نصب سوئیت شناسایی و با `shutil.rmtree(..., ignore_errors=True)` پاک می‌کرد. اگر کاربری آن فایل را در پوشه `Downloads` یا `Desktop` دانلود و اجرا می‌کرد، محتویات همان پوشه پاک می‌شد.

به همین دلیل:
1. تمام نسخه‌های قدیمی و فایل‌های `AntigravitySuite-Uninstaller.exe` باگ‌دار از گیتهاب **حذف کامل** شدند.
2. آن‌اینستالر جدید از نسخه `v3.0.0+` به‌طور کامل با **Rust** بازنویسی شده و در `v3.1.1` لایه‌های حفاظتی مضاعف زیر روی آن قفل شده است.

## تضمین‌های امنیتی در سورس جدید (`src/platform.rs` و `src/uninstaller.rs`)

1. **ممنوعیت مطلق حذف پوشه محل اجرا (`exe_dir`):** تابع `run_full_uninstall` اصلاً پوشه محل اجرای فایل (`current_exe().parent()`) را پاک نمی‌کند و تابع `is_safe_to_delete_dir` صراحتاً آن را رد می‌کند.
2. **محافظت سخت از پوشه‌های کاربر و سیستم (`is_safe_to_delete_dir`):** حذف پوشه‌های `Downloads`، `Desktop`، `Documents`، `Pictures`، `Music`، `Videos`، `AppData`، مسیر خانه کاربر (`USERPROFILE`/`HOME`)، ریشه درایوها (`C:\`، `/`)، `C:\Users` و پروفایل میزبان `C:\Gravity-3` در سطح کد مسدود شده است.
3. **حذف ایمن بدون دنبال‌کردن Junction / Symlink (`remove_dir_safe_no_follow`):** هنگام فعال‌بودن گزینه اختیاری `delete_profiles`، اگر داخل پروفایل ایزوله میانبر NTFS Junction (مثل پل به `Downloads` یا `Desktop`) وجود داشته باشد، فقط خود لینک Junction جدا می‌شود و هیچ‌گاه وارد پوشه هدف نمی‌شود.
4. **پشتیبانی از حالت پیش‌نمایش بدون تغییر (`--cli --dry-run`):** پیش از اجرای هر تغییری می‌توانید گزارش دقیق کارها را بدون دست‌زدن به دیسک مشاهده کنید.

## ساخت و اجرای تست‌های امنیتی (Build & Verify)

```bash
cd uninstaller-src
cargo test
cargo build --release
./target/release/AntigravitySuite-Uninstaller --cli --dry-run
```

## ساختار فایل‌ها

- [`src/main.rs`](src/main.rs) — نقطه ورود CLI و رابط وب/دسکتاپ محلی (`--cli --dry-run`، `--reset-cache`، `--delete-profiles`)
- [`src/uninstaller.rs`](src/uninstaller.rs) — منطق بازگردانی بکاپ‌های IDE، حذف افزونه‌های سوئیت، پاک‌سازی هارنس و میانبرها
- [`src/platform.rs`](src/platform.rs) — گاردهای امنیتی `is_safe_to_delete_dir`، تشخیص ری‌پارس‌پوینت و `remove_dir_safe_no_follow` به همراه تست‌های واحد
- [`src/desktop.rs`](src/desktop.rs) — سرور محلی UI (Axum + WebView2 در ویندوز)
- [`ui/UninstallerView.tsx`](ui/UninstallerView.tsx) — کامپوننت رابط کاربری بخش Uninstaller در TypeScript/React
