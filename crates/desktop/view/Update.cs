using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Threading;

namespace RustDeck {
public partial class View {
    CancellationTokenSource updateCancel;
    Updater.Release updateFound;
    DispatcherTimer updateTimer;
    bool automaticCheck;

    // RustyFiles installs its own versions. Its ZIP omits the console even when
    // extracted outside the host, where the normal look path would be absent.
    bool ManagedByHost { get {
        return S(config, "path") != "" || !File.Exists(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "rustdeck.com"));
    } }
    bool Installed { get {
        string expected = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "RustDeck Systems");
        return String.Equals(AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar),
            expected, StringComparison.OrdinalIgnoreCase) && File.Exists(Path.Combine(expected, "uninstall.exe"));
    } }
    bool UpdateBusy { get {
        return applying || waiting || I(data,"count") > 0 || invalid.Count > 0 || fieldEdits.Count > 0 ||
            S(data,"page") == "editor" || tags.ContainsKey("ed:saveRule");
    } }

    /// Runs once after the preference is read, and again if it is turned on later.
    void ScheduleUpdates() {
        if (!B(prefs, "updates") || ManagedByHost) {
            if (updateTimer != null) { updateTimer.Stop(); updateTimer = null; }
            if (automaticCheck && updateCancel != null) updateCancel.Cancel();
            return;
        }
        if (updateTimer != null) return;
        updateTimer = Later(8000, delegate {
            CheckForUpdates(false);
            // Later() stops its timer. Look again once a day while the window stays open.
            if (updateTimer != null) { updateTimer.Interval = TimeSpan.FromHours(24); updateTimer.Start(); }
        });
        updateTimer.Start();
    }
    void StopUpdates() {
        if (updateTimer != null) updateTimer.Stop();
        if (updateCancel != null) updateCancel.Cancel();
    }
    void UpdateAction(string action) {
        if (action == "update:cancel") { if (updateCancel != null) updateCancel.Cancel(); Dismiss(); }
        else if (action == "update:install") InstallUpdate();
        else if (action == "update:check") CheckForUpdates(true);
    }
    void Notice(string title, string message) {
        Dialog(title, message, new[] { Spec("close", T("Close", "بستن")) }, null);
    }

    async void CheckForUpdates(bool asked) {
        if (updateCancel != null || quitting || ManagedByHost || (!asked && !B(prefs,"updates"))) return;
        automaticCheck = !asked;
        var source = updateCancel = new CancellationTokenSource();
        if (asked) {
            Dialog(T("Checking for updates", "بررسی به‌روزرسانی"), T("Contacting GitHub…", "در حال اتصال به گیت‌هاب…"),
                new[] { Spec("update:cancel", T("Cancel", "لغو")) }, null);
            overlay.Unloaded += delegate { if (updateCancel == source) source.Cancel(); };
        }
        var shown = overlay;
        Updater.Release found = null;
        string failure = null;
        string running = S(config, "version");
        try { found = await Task.Run(() => Updater.Check(running, source.Token)); }
        catch (Exception e) { failure = UpdateFailure(e); }
        bool cancelled = source.IsCancellationRequested || (asked && overlay != shown);
        automaticCheck = false; updateCancel = null; source.Dispose();
        // An automatic check never interrupts another dialog or reports a failed request.
        if (quitting || cancelled || ManagedByHost ||
            (!asked && (found == null || overlay != null || UpdateBusy || !B(prefs,"updates")))) return;
        if (failure != null) { Alert(failure); return; }
        if (found == null) {
            Notice(T("No update found", "به‌روزرسانی پیدا نشد"), T("You have the latest published version.", "آخرین نسخهٔ منتشرشده را دارید."));
            return;
        }
        string size = (found.Size / 1048576.0).ToString("0.0", System.Globalization.CultureInfo.InvariantCulture);
        string title = T("Version " + found.Version + " is available", "نسخهٔ " + found.Version + " موجود است");
        if (!Installed) {
            var copy = Spec("", T("Copy link", "کپی پیوند")); copy["copy"] = found.Page;
            Dialog(title, T("This is a portable copy. Download the new version from the project page and replace this folder.",
                "این نسخهٔ قابل‌حمل است. نسخهٔ جدید را از صفحهٔ پروژه دریافت و جایگزین این پوشه کنید.") + "\n\n" + found.Page,
                new[] { Spec("close", T("Later", "بعداً")), copy }, null);
            return;
        }
        updateFound = found;
        var install = Spec("update:install", T("Download and install", "دریافت و نصب")); install["primary"] = true;
        Dialog(title, T("Downloads " + size + " MB from GitHub and checks it against the published SHA-256. RustDeck then closes and the installer opens. The installer is not code signed.",
            size + " مگابایت از گیت‌هاب دریافت و با SHA-256 منتشرشده مقایسه می‌شود. سپس برنامه بسته و نصب‌کننده باز می‌شود. نصب‌کننده امضای دیجیتال ندارد."),
            new[] { Spec("close", T("Later", "بعداً")), install }, null);
        overlay.Unloaded += delegate { if (updateFound == found) updateFound = null; };
    }

    async void InstallUpdate() {
        var release = updateFound;
        if (release == null || updateCancel != null || quitting || ManagedByHost || !Installed) return;
        updateFound = null;
        if (UpdateBusy) {
            Alert(T("Apply or discard your draft before updating.", "پیش از به‌روزرسانی پیش‌نویس را اعمال یا رد کنید."));
            return;
        }
        var source = updateCancel = new CancellationTokenSource();
        Dialog(T("Downloading version " + release.Version, "در حال دریافت نسخهٔ " + release.Version), T("The installer opens when the download has been checked.", "نصب‌کننده پس از بررسی فایل باز می‌شود."),
            new[] { Spec("update:cancel", T("Cancel", "لغو")) }, null);
        var shown = overlay;
        shown.Unloaded += delegate { if (updateCancel == source) source.Cancel(); };
        string path = null, failure = null;
        FileStream file = null;
        try { file = await Task.Run(() => Updater.Download(release, source.Token, out path)); }
        catch (Exception e) { failure = UpdateFailure(e); }
        // Closing the dialog in any way cancels the update.
        bool cancelled = quitting || source.IsCancellationRequested || overlay != shown;
        updateCancel = null; source.Dispose();
        if (!cancelled && failure == null && (UpdateBusy || ManagedByHost || !Installed))
            failure = T("RustDeck changed while downloading. Check for updates again.", "وضعیت برنامه هنگام دریافت تغییر کرد. دوباره به‌روزرسانی را بررسی کنید.");
        if (!cancelled && failure == null) {
            try {
                var start = new ProcessStartInfo(path) { UseShellExecute = true, WorkingDirectory = Path.GetDirectoryName(path) };
                using (var installer = Process.Start(start)) {
                    if (installer == null) throw new InvalidOperationException();
                }
            } catch (System.ComponentModel.Win32Exception e) { failure = T("Windows did not open the installer. ", "ویندوز نصب‌کننده را باز نکرد. ") + e.Message; }
            catch (Exception e) { failure = UpdateFailure(e); }
            if (failure == null) {
                file.Dispose();
                forceExit = true; Close();
                return;
            }
        }
        if (file != null) { file.Dispose(); Updater.Remove(path); }
        if (!cancelled) Alert(failure);
    }

    string UpdateFailure(Exception e) {
        var web = e as WebException;
        if (e is Updater.UpdateException && (e.Message == "checksum" || e.Message == "size"))
            return T("The download does not match the published checksum. Nothing was installed.", "فایل دریافتی با SHA-256 منتشرشده یکسان نیست. چیزی نصب نشد.");
        if (e is Updater.UpdateException && e.Message == "files")
            return T("The release has no verifiable installer. Check the project page.", "نصب‌کنندهٔ قابل تأیید پیدا نشد. صفحهٔ پروژه را بررسی کنید.");
        if (e is System.Runtime.InteropServices.COMException || (e is Updater.UpdateException && e.Message == "policy"))
            return T("Windows could not approve the downloaded file. Nothing was installed.", "ویندوز نتوانست فایل دریافتی را تأیید کند. چیزی نصب نشد.");
        var response = web == null ? null : web.Response as HttpWebResponse;
        if (response != null && ((int)response.StatusCode == 403 || (int)response.StatusCode == 429))
            return T("GitHub is limiting requests. Try again in an hour.", "گیت‌هاب درخواست‌ها را محدود کرده است. یک ساعت دیگر تلاش کنید.");
        if (web != null) return T("GitHub could not be reached. Check your connection.", "دسترسی به گیت‌هاب ممکن نشد. اتصال را بررسی کنید.");
        return T("The update could not be completed. Nothing was installed.", "به‌روزرسانی کامل نشد. چیزی نصب نشد.");
    }
}
}
