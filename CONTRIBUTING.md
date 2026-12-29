# Contributing to RustDeck Systems

English and Persian reports are welcome. Use [Issues](https://github.com/justbehrad/rustdeck-systems/issues) to describe a reproducible problem or propose a change. For a small fix, fork the repository and open a focused pull request against main.

برای گزارش مشکل، مراحل تکرار، نتیجهٔ مورد انتظار، نسخهٔ ویندوز و زبان برنامه را بنویسید. پیش از ارسال تصویر، نام دستگاه، آدرس شبکه، شناسه‌ها و اطلاعات شخصی را حذف کنید. پیشنهادها و درخواست‌های ادغام فارسی هم پذیرفته می‌شوند.

## Good starting points

- Check keyboard navigation and Narrator on a specific screen. Record the focused element before and after the action.
- Improve Persian search with a regression test for the exact query, including alternate spellings.
- Verify one Settings link on a specific Windows edition and report the actual destination in the coverage matrix.
- Measure startup, scrolling or traffic graph overhead. Record hardware, power mode, build and sampling method.

## Before submitting

Follow the [Windows build](README.md#build-from-source). Run format, Clippy, tests and a locked release build. For a UI change include a screenshot in both directions, a narrow window and a list of any untested states. Use isolated data and a disposable account or VM for write tests. Changing LOCALAPPDATA alone does **not** isolate Windows settings.

Keep write paths in the shared application engine. Add coverage for stale values, unavailable targets, failure after a partial change and undo. Keep network activity user initiated and disclose destination, cost and retained data. Keep new UI text available in English and Persian. For dependency changes review the license and regenerate NOTICE.md with packaging/notices.ps1.

Do not upload local databases, real diagnostic reports, profile exports, paths, network identifiers or credentials. If you find a security issue, send a private report through GitHub when available. Keep sensitive details out of public issues.

Contributions are accepted under the project MIT license. Keep third-party attribution intact.
