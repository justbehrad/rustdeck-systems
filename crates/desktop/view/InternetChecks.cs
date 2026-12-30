using System;
using System.Collections.Generic;
using System.Globalization;
using System.Net.NetworkInformation;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Automation.Peers;
using System.Windows.Controls;
using System.Windows.Documents;
using D = System.Collections.Generic.Dictionary<string,object>;

namespace RustDeck {
public partial class View {
    // A person starts each test after seeing where it connects. Nothing here runs by itself.
    // These literals are the only destinations. NetProbe.cs does the network work and sets its limits.
    const string MicrosoftHost = "www.microsoft.com";
    const string DownloadHost = "speed.cloudflare.com";
    const int TestBytes = 5000000, LatencyCount = 10, LatencyGap = 200;
    // 0 DNS, 1 HTTPS, 2 download, 3 repeated connections. The download comes last because it needs the most data.
    static readonly int[] checkOrder = { 0, 1, 3, 2 };
    readonly ProbeResult[] internetResults = new ProbeResult[4];
    int internetPrompt = -1, internetRunning = -1, internetOpened;
    string internetStep = "";
    TextBlock internetStepText;
    StackPanel internetPanel;
    CancellationTokenSource internetCancel;

    static ProbeLimits CheckLimits(int i) {
        if (i == 0) return new ProbeLimits { Lookup = 10000, Total = 10000 };
        if (i == 2) return new ProbeLimits { Total = 30000 };
        // Windows repeats an unanswered connection request after one second. A sample must not include that.
        if (i == 3) return new ProbeLimits { Lookup = 4000, Connect = 1000 };
        return new ProbeLimits();
    }
    static ProbeResult CheckNetwork(int i, CancellationToken token, Action<string,int> progress) {
        var probe = new NetProbe(i == 2 ? DownloadHost : MicrosoftHost, 443, CheckLimits(i), token) { Progress = progress };
        var r = i == 0 ? probe.Lookup() : i == 1 ? probe.Https("/") :
            i == 2 ? probe.Download("/__down?bytes=" + TestBytes.ToString(CultureInfo.InvariantCulture), TestBytes) :
            probe.Latency(LatencyCount, LatencyGap);
        // Without any connection Windows reports an unknown name, which would point to the wrong cause.
        if (r.Error != null && r.Error != "cancel" && r.Stage == "lookup" && !NetworkInterface.GetIsNetworkAvailable()) r.Error = "unreachable";
        return r;
    }

    string CheckTitle(int i) {
        if (i == 0) return T("DNS lookup", "زمان پاسخ DNS");
        if (i == 1) return T("Secure connection", "اتصال امن HTTPS");
        if (i == 2) return T("Download speed", "سرعت دانلود");
        return T("Connection latency", "تأخیر اتصال");
    }
    string CheckSummary(int i) {
        if (i == 0) return T("Windows resolver time, including cached replies.", "زمان پاسخ ویندوز با احتساب نتایج ذخیره‌شده.");
        if (i == 1) return T("Time for each step of one HTTPS connection.", "زمان هر مرحله از یک اتصال HTTPS.");
        if (i == 2) return T("One 5 MB sample. Connecting is timed apart from the speed.", "یک نمونهٔ ۵ مگابایتی. زمان اتصال جدا از سرعت سنجیده می‌شود.");
        return T("Ten short connections, at least 200 ms apart.", "ده اتصال کوتاه با دست‌کم ۲۰۰ میلی‌ثانیه فاصله.");
    }
    // Everything a person needs before agreeing: where, how, how much and how long.
    List<string[]> CheckReview(int i) {
        string where = i == 0 ? MicrosoftHost : i == 1 ? "https://" + MicrosoftHost + "/" :
            i == 2 ? "https://" + DownloadHost + "/__down?bytes=" + TestBytes : MicrosoftHost + ":443";
        string how = i == 0 ? T("DNS, asked by Windows", "DNS از طریق ویندوز") :
            i == 1 ? T("HTTPS on port 443, only the header of the answer", "HTTPS روی درگاه ۴۴۳، فقط سرآیند پاسخ") :
            i == 2 ? T("HTTPS on port 443, one test file", "HTTPS روی درگاه ۴۴۳، یک فایل آزمایشی") :
            T("TCP on port 443, nothing is requested", "TCP روی درگاه ۴۴۳، بدون هیچ درخواستی");
        string much = i == 0 ? T("Less than 1 kB", "کمتر از ۱ کیلوبایت") :
            i == 1 ? T("About 10 kB, never more than 100 kB", "حدود ۱۰ کیلوبایت و هرگز بیش از ۱۰۰ کیلوبایت") :
            i == 2 ? T("5 MB plus about 5% for the connection", "۵ مگابایت به‌علاوهٔ حدود ۵٪ برای اتصال") :
            T("About 6 kB for all ten connections", "حدود ۶ کیلوبایت برای هر ده اتصال");
        return new List<string[]> {
            new[] { T("Destination", "مقصد"), where }, new[] { T("Protocol", "پروتکل"), how }, new[] { T("Data", "حجم داده"), much },
            new[] { T("Time limit", "مهلت"), CheckLimits(i).Total / 1000 + T(" seconds", " ثانیه") }
        };
    }
    string CheckPrivacy(int i) {
        if (i == 0) return T("Windows may send this name to your DNS service, which sees your IP address. Cancel ends the wait, but Windows may still finish a question that it already sent.",
            "ویندوز ممکن است این نام را برای سرویس DNS شما بفرستد و آن سرویس نشانی IP شما را می‌بیند. لغو به انتظار پایان می‌دهد، ولی ویندوز ممکن است پرسشی را که فرستاده تا آخر دنبال کند.");
        if (i == 1) return T("Microsoft sees your public IP address and this request. No cookies, no account and no page content.",
            "مایکروسافت نشانی IP عمومی شما و این درخواست را می‌بیند. کوکی، حساب کاربری یا محتوای صفحه در کار نیست.");
        if (i == 2) return T("Cloudflare sees your public IP address and this request. Data charges may apply.",
            "کلادفلر نشانی IP عمومی شما و این درخواست را می‌بیند. ممکن است هزینهٔ اینترنت داشته باشد.");
        return T("Microsoft sees your public IP address and ten short connections. If Windows uses a proxy, the test ends before it connects.",
            "مایکروسافت نشانی IP عمومی شما و ده اتصال کوتاه را می‌بیند. اگر ویندوز از پراکسی استفاده کند، آزمون پیش از اتصال پایان می‌یابد.");
    }
    string CheckStep(string stage) {
        switch (stage) {
            case "search": return T("proxy search", "جست‌وجوی پراکسی");
            case "lookup": return T("name lookup", "یافتن نشانی");
            case "connect": return T("TCP connection", "اتصال TCP");
            case "tunnel": return T("tunnel through the proxy", "تونل از راه پراکسی");
            case "tls": return T("TLS handshake", "برقراری TLS");
            case "answer": return T("waiting for the answer", "انتظار برای پاسخ");
            case "transfer": return T("download", "دریافت داده");
            default: return T("starting", "شروع");
        }
    }

    static string CheckNumber(double n) { return n.ToString(n < 10 ? "0.00" : n < 100 ? "0.0" : "0", CultureInfo.InvariantCulture); }
    string CheckTime(double ms) {
        return ms >= 10000 ? CheckNumber(ms / 1000) + T(" s", " ثانیه") :
            ms.ToString(ms < 100 ? "0.0" : "0", CultureInfo.InvariantCulture) + T(" ms", " میلی‌ثانیه");
    }
    string CheckMegabytes(int bytes) { return (bytes / 1e6).ToString("0.00", CultureInfo.InvariantCulture); }

    // One line that says how the test ended.
    string CheckMessage(int i, ProbeResult r) {
        switch (r.Error == "timeout" && r.Stage == "lookup" ? "dns" : r.Error) {
            case null: break;
            case "name": return T("No address for this name", "نشانی‌ای برای این نام پیدا نشد");
            case "dns": return T("No answer from a DNS server", "سرور DNS پاسخ نداد");
            case "unreachable": return T("No route to this address", "مسیری به این نشانی نیست");
            case "refused": return T("Connection refused", "اتصال پذیرفته نشد");
            case "denied": return T("Blocked on this PC", "در همین رایانه مسدود شد");
            case "timeout": return T("Timed out: ", "مهلت تمام شد: ") + CheckStep(r.Stage);
            case "closed": return T("Connection closed: ", "اتصال قطع شد: ") + CheckStep(r.Stage);
            case "mismatch": return T("Certificate for another name", "گواهی برای نام دیگری است");
            case "expired": return T("Certificate not valid today", "گواهی امروز معتبر نیست");
            case "untrusted": return T("Certificate not trusted", "گواهی مورد اعتماد نیست");
            case "tls": return T("No secure connection", "اتصال امن برقرار نشد");
            case "answer": return T("Unexpected answer", "پاسخ غیرمنتظره");
            case "http": return T("Request declined: HTTP ", "درخواست پذیرفته نشد: HTTP ") + r.Http;
            case "payload": return T("Incomplete or unexpected sample", "نمونه ناقص یا غیرمنتظره بود");
            case "proxy": return r.Http > 0 ? T("The proxy declined: HTTP ", "پراکسی نپذیرفت: HTTP ") + r.Http : T("Proxy not reachable", "پراکسی در دسترس نیست");
            case "login": return T("The proxy asks for a sign-in", "پراکسی نام کاربری و رمز می‌خواهد");
            case "proxied": return T("Not measured because of a proxy", "به‌خاطر پراکسی اندازه‌گیری نشد");
            case "cancel": return T("Canceled", "لغو شد");
            default: return T("The test could not finish", "آزمون کامل نشد");
        }
        string time = CheckTime(r.Milliseconds);
        if (i == 0) return r.Count + T(r.Count == 1 ? " address in " : " addresses in ", " نشانی در ") + time;
        if (i == 1) return T("Secure connection in ", "اتصال امن در ") + time;
        if (i == 2) return CheckNumber(r.Count * 8 / (1000 * r.Milliseconds)) + T(" Mbps", " مگابیت بر ثانیه");
        return T("Median ", "میانه: ") + time;
    }

    // The measured steps. A failed test still shows the steps before the failure.
    List<string[]> CheckDetails(int i, ProbeResult r) {
        var rows = new List<string[]>();
        Action<string,string> add = (label, value) => rows.Add(new[] { label, value });
        Action<string,double> step = (label, ms) => { if (ms >= 0) add(label, CheckTime(ms)); };
        if (i == 0) {
            if (r.Error == null) add(T("Addresses", "نشانی‌ها"), "IPv4: " + r.IPv4 + ", IPv6: " + r.IPv6);
            return rows;
        }
        if (r.Search >= 100) step(T("Proxy search", "جست‌وجوی پراکسی"), r.Search);
        if (i == 3) {
            if (r.Samples.Count == 0) return rows;
            add(T("Answered", "پاسخ‌داده‌شده"), r.Count + T(" of ", " از ") + r.Samples.Count);
            step(T("Fastest", "سریع‌ترین"), ProbeStats.Rank(r.Samples, 0));
            step(T("Slowest, also the 95th percentile", "کندترین، برابر با صدک ۹۵"), ProbeStats.Rank(r.Samples, 95));
            step(T("Variation between neighbours", "نوسان نمونه‌های پیاپی"), ProbeStats.Variation(r.Samples));
        } else {
            if (!r.Proxied) step(T("Name lookup", "یافتن نشانی"), r.Lookup);
            step(r.Proxied ? T("TCP connection to the proxy", "اتصال TCP به پراکسی") : T("TCP connection", "اتصال TCP"), r.Connect);
            step(T("Tunnel through the proxy", "تونل از راه پراکسی"), r.Tunnel);
            step(T("TLS handshake", "برقراری TLS"), r.Handshake);
            step(T("First byte of the answer", "نخستین بایت پاسخ"), r.Answer);
            if (r.Error == null && i == 2) add(T("Transfer", "دریافت داده"), CheckMegabytes(r.Count) + T(" MB in ", " مگابایت در ") + CheckTime(r.Transfer));
            if (r.Http > 0 && i == 1) add(T("Answer", "پاسخ"), "HTTP " + r.Http + (r.Redirect ? T(", redirect not followed", "، تغییر مسیر دنبال نشد") : ""));
        }
        if (r.Family != null && (r.Tls != null || !r.Proxied)) add(T("Connection", "نوع اتصال"), (r.Tls ?? "TCP") + (r.Proxied ? "" : ", " + r.Family));
        return rows;
    }

    // Things that change how the numbers should be read.
    List<string> CheckNotes(int i, ProbeResult r) {
        var notes = new List<string>();
        if (r.Missed > 0 && r.Family != null) notes.Add(r.MissedFamily == r.Family ?
            T("The first address did not answer, so another one was used.", "نشانی اول پاسخ نداد و از نشانی دیگری استفاده شد.") :
            String.Format(T("{0} did not answer, so {1} was used.", "{0} پاسخ نداد و از {1} استفاده شد."), r.MissedFamily, r.Family));
        if (r.Error != null) return notes;
        if (r.Proxied) notes.Add(T("Windows uses a proxy for this address. The way from the proxy to the server is part of these times.",
            "ویندوز برای این نشانی از پراکسی استفاده می‌کند. مسیر پراکسی تا سرور هم بخشی از این زمان‌هاست."));
        if (i == 1 && r.Http >= 500) notes.Add(T("The server reported an error, but the connection itself works.", "سرور خطا گزارش کرد، ولی خود اتصال کار می‌کند."));
        else if (i == 1 && r.Http >= 400) notes.Add(T("Servers often decline a request that does not come from a browser. The connection itself works.",
            "سرورها اغلب درخواستی را که از مرورگر نیامده نمی‌پذیرند. خود اتصال کار می‌کند."));
        if (i == 2 && r.Transfer < 1000) notes.Add(T("Short sample: it took less than a second, so a fast line can be faster than this.",
            "نمونهٔ کوتاه: کمتر از یک ثانیه طول کشید، پس سرعت یک خط پرسرعت می‌تواند بیشتر از این باشد."));
        if (i == 3 && r.Count < r.Samples.Count) notes.Add(String.Format(
            T("{0} of {1} connections got no answer within a second.", "{0} از {1} اتصال در یک ثانیه پاسخی نگرفت."), r.Samples.Count - r.Count, r.Samples.Count));
        if (i == 3 && r.Samples.Count < LatencyCount) notes.Add(T("The time limit ended this test early.", "این آزمون با پایان مهلت زودتر تمام شد."));
        return notes;
    }

    // What a person may conclude from the result, and what not.
    string CheckMeaning(int i, ProbeResult r) {
        switch (r.Error == "timeout" && r.Stage == "lookup" ? "dns" : r.Error) {
            case "cancel": return "";
            case null:
                if (i == 0) return T("Windows can find this name now. A very short time usually means that the answer was already stored on this PC. Other names can behave differently.",
                    "ویندوز اکنون این نام را پیدا می‌کند. زمان بسیار کوتاه معمولاً یعنی پاسخ از قبل در این رایانه ذخیره بوده است. نام‌های دیگر ممکن است رفتار متفاوتی داشته باشند.");
                if (i == 1) return T("This PC reached this server with a valid certificate. Other sites, apps and moments can differ. A VPN on the route is part of the result.",
                    "این رایانه با گواهی معتبر به این سرور رسید. سایت‌ها، برنامه‌ها و زمان‌های دیگر می‌توانند متفاوت باشند. اگر VPN در مسیر باشد، بخشی از این نتیجه است.");
                if (i == 2) return T("One download from one server over one connection. It is a sample, not a guaranteed speed. Wi-Fi, other downloads, a VPN and the server all affect it.",
                    "یک دانلود از یک سرور با یک اتصال. این یک نمونه است و سرعت را تضمین نمی‌کند. وای‌فای، دانلودهای دیگر، VPN و خود سرور بر آن اثر دارند.");
                return T("The time to open a connection is close to one round trip to this server. Games and calls use other servers. Ten samples can miss rare delays. If a VPN is on the route, its delay is included.",
                    "زمان باز شدن اتصال تقریباً برابر یک رفت‌وبرگشت تا این سرور است. بازی‌ها و تماس‌ها از سرورهای دیگری استفاده می‌کنند. ده نمونه ممکن است تأخیرهای نادر را نشان ندهد. اگر VPN در مسیر باشد، تأخیر آن هم حساب شده است.");
            case "name": return T("The DNS service knows no address for it. This PC may be offline, or a filter or a wrong DNS setting hides the name.",
                "سرویس DNS نشانی‌ای برای آن نمی‌شناسد. شاید این رایانه آفلاین باشد، یا یک فیلتر یا تنظیم نادرست DNS این نام را پنهان کرده باشد.");
            case "dns": return T("The DNS server stayed silent or could not find out. Check the DNS settings, the connection and any VPN. This says nothing about the website itself.",
                "سرور DNS ساکت ماند یا نتوانست پاسخ را پیدا کند. تنظیمات DNS، اتصال و VPN را بررسی کنید. این نتیجه چیزی دربارهٔ خود سایت نمی‌گوید.");
            case "unreachable": return T("Windows has no connection or no path to this address. Check the cable, Wi-Fi, airplane mode and any VPN.",
                "ویندوز اتصال یا مسیری به این نشانی ندارد. کابل، وای‌فای، حالت هواپیما و VPN را بررسی کنید.");
            case "refused": return T("Something answered and declined the connection. It can be a firewall, a filter or the server. This test cannot tell which one.",
                "چیزی پاسخ داد و اتصال را نپذیرفت. ممکن است فایروال، فیلتر یا خود سرور باشد. این آزمون نمی‌تواند بگوید کدام.");
            case "denied": return T("Windows did not allow this connection. A firewall or a security program on this PC is the usual reason.",
                "ویندوز اجازهٔ این اتصال را نداد. معمولاً فایروال یا یک برنامهٔ امنیتی در همین رایانه علت آن است.");
            case "timeout":
                if (r.Stage == "search") return T("Windows did not finish looking for a proxy script. If this network has none, automatic proxy detection can be turned off in the Windows proxy settings.",
                    "ویندوز جست‌وجوی اسکریپت پراکسی را به‌موقع تمام نکرد. اگر این شبکه چنین اسکریپتی ندارد، می‌توانید تشخیص خودکار پراکسی را در تنظیمات پراکسی ویندوز خاموش کنید.");
                if (r.Stage == "transfer") return String.Format(T("{0} of 5 MB arrived in time. The line is slow or stalled right now. This does not tell whether anyone limits it.",
                    "{0} از ۵ مگابایت به‌موقع رسید. خط اکنون کند است یا متوقف شده. این نتیجه نشان نمی‌دهد که کسی آن را محدود کرده باشد."), CheckMegabytes(r.Count));
                return T("No answer came in time. A slow network, a firewall, a VPN or the server can be the reason. This is not proof of censorship.",
                    "پاسخی به‌موقع نرسید. شبکهٔ کند، فایروال، VPN یا سرور می‌تواند علت باشد. این نتیجه سانسور را ثابت نمی‌کند.");
            case "closed": return T("The connection ended before the test did. The server or any device on the route can do that. This test cannot tell which one.",
                "اتصال پیش از پایان آزمون بسته شد. سرور یا هر دستگاهی در مسیر می‌تواند این کار را بکند. این آزمون نمی‌تواند بگوید کدام.");
            case "mismatch": return T("Something other than this site answered, for example a Wi-Fi sign-in page, a filter or a wrong DNS entry. The test ended the connection.",
                "چیزی غیر از این سایت پاسخ داد، مثلاً صفحهٔ ورود وای‌فای، یک فیلتر یا رکورد نادرست DNS. آزمون اتصال را بست.");
            case "expired": return T("The certificate has expired or is not valid yet. Check the date and time of this PC first.",
                "گواهی منقضی شده یا هنوز معتبر نشده است. اول تاریخ و ساعت این رایانه را بررسی کنید.");
            case "untrusted": return T("Windows does not know who issued this certificate. Security software or a company network can replace it, and so can an attacker. Enter no passwords on this network until you know the reason.",
                "ویندوز صادرکنندهٔ این گواهی را نمی‌شناسد. نرم‌افزار امنیتی یا شبکهٔ شرکت می‌تواند آن را عوض کند و یک مهاجم هم می‌تواند. تا علت را نمی‌دانید در این شبکه رمزی وارد نکنید.");
            case "tls": return T("Both sides found no common TLS version, or the answer was not TLS at all. A filter, security software or the server can be the reason.",
                "دو طرف نسخهٔ مشترکی از TLS پیدا نکردند یا پاسخ اصلاً TLS نبود. فیلتر، نرم‌افزار امنیتی یا سرور می‌تواند علت باشد.");
            case "answer": return T("What came back was not a normal HTTP answer or was too large. A proxy or a filter on the route can be the reason.",
                "آنچه برگشت یک پاسخ عادی HTTP نبود یا بیش از حد بزرگ بود. پراکسی یا فیلتری در مسیر می‌تواند علت باشد.");
            case "http": return T("The server or a proxy did not accept this request, although a connection exists. Try again later.",
                "سرور یا پراکسی این درخواست را نپذیرفت، هرچند اتصال برقرار است. بعداً دوباره امتحان کنید.");
            case "payload": return String.Format(T("{0} of exactly 5 MB arrived. No speed is calculated from any other amount.",
                "به‌جای ۵ مگابایت دقیق، {0} مگابایت رسید. از مقدار دیگر سرعتی محاسبه نمی‌شود."), CheckMegabytes(r.Count));
            case "proxy": return r.Http > 0 ? T("The proxy answered but did not connect to this server. Its rules or its own connection can be the reason.",
                    "پراکسی پاسخ داد ولی به این سرور وصل نشد. قواعد پراکسی یا اتصال خود آن می‌تواند علت باشد.") :
                T("Windows sends this request to a proxy that did not answer. Check the proxy setting and the program that provides the proxy.",
                "ویندوز این درخواست را به پراکسی می‌فرستد و پراکسی پاسخ نداد. تنظیم پراکسی و برنامه‌ای را که آن را فراهم می‌کند بررسی کنید.");
            case "login": return T("This test never sends credentials, so it ends here. Apps that can sign in to the proxy may still work.",
                "این آزمون هرگز نام کاربری یا رمز نمی‌فرستد و همین‌جا پایان می‌یابد. برنامه‌هایی که می‌توانند وارد پراکسی شوند شاید کار کنند.");
            case "proxied": return T("Windows uses a proxy for this address. Direct connections would go around it and measure a different route, so none was opened.",
                "ویندوز برای این نشانی از پراکسی استفاده می‌کند. اتصال مستقیم آن را دور می‌زد و مسیر دیگری را می‌سنجید، پس هیچ اتصالی باز نشد.");
            default: return T("Windows reported an error that this test does not know. Check the connection and try again.",
                "ویندوز خطایی گزارش کرد که این آزمون نمی‌شناسد. اتصال را بررسی کنید و دوباره امتحان کنید.");
        }
    }
    // Holds the public destination and the numbers. The result itself never contains an address.
    string CheckReport(int i) {
        var r = internetResults[i];
        var lines = new List<string> {
            CheckTitle(i) + "  ·  " + (i == 2 ? DownloadHost : MicrosoftHost) + "  ·  " + r.Time.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture),
            CheckMessage(i, r)
        };
        foreach (var row in CheckDetails(i, r)) lines.Add(row[0] + ": " + row[1]);
        lines.AddRange(CheckNotes(i, r));
        string meaning = CheckMeaning(i, r);
        if (meaning != "") lines.Add(T("What this shows: ", "معنی این نتیجه: ") + meaning);
        return String.Join(Environment.NewLine, lines);
    }

    void StopInternetChecks() {
        var old = internetCancel;
        internetCancel = null;
        if (old != null) old.Cancel();
        internetPrompt = internetRunning = -1;
        internetPanel = null;
        internetStepText = null;
    }
    async void StartInternetCheck(int i) {
        if (internetRunning >= 0 || internetPrompt != i || internetPanel == null) return;
        var source = new CancellationTokenSource();
        var token = source.Token;
        internetCancel = source;
        internetRunning = i;
        internetPrompt = -1;
        internetStep = CheckStep("");
        DrawInternetChecks(i, true);
        string stage = null;
        Action<string,int> progress = (at, amount) => Dispatcher.BeginInvoke(new Action(delegate {
            if (internetCancel != source) return;
            stage = at;
            internetStep = i == 3 && amount > 0 ? amount + T(" of ", " از ") + LatencyCount :
                CheckStep(at) + (at == "transfer" ? " " + amount + (fa ? "٪" : "%") : "");
            if (internetStepText != null) internetStepText.Text = CheckText(CheckRunning(),12,"accent").Text;
        }));
        var check = Task.Run(() => CheckNetwork(i, token, progress));
        // The test keeps its own limits. The extra time is for a Windows call that nothing can interrupt, like the
        // search for a proxy script or a missing root certificate. The page does not wait for it after a cancel.
        await Task.WhenAny(check, Task.Delay(CheckLimits(i).Total + 2000, token));
        bool canceled = token.IsCancellationRequested;
        var result = canceled || !check.IsCompleted ? new ProbeResult { Error = canceled ? "cancel" : "timeout", Stage = stage } : check.Result;
        source.Cancel();
        var disposal = check.ContinueWith(t => source.Dispose(), TaskScheduler.Default);
        if (internetCancel != source) return;
        internetResults[i] = result;
        internetCancel = null;
        internetRunning = -1;
        DrawInternetChecks(i, false);
    }
    string CheckRunning() { return T("Checking: ", "در حال بررسی: ") + internetStep; }

    Button CheckButton(string caption, string key, Action action, bool primary = false) {
        var spec = Spec("",caption);
        spec["primary"] = primary;
        var b = ButtonFor(spec);
        AutomationProperties.SetAutomationId(b, "network.check." + key);
        b.Click += delegate { action(); };
        return b;
    }
    // Numbers follow the language of the page. Names like IPv6, TLS 1.3 and HTTP 302 and whole addresses do not.
    TextBlock CheckText(string text, int size, string role, bool bold = false) {
        var t = Txt(text, size, role, bold);
        if (!fa) return t;
        if (!Regex.IsMatch(text, "[\u0600-\u06FF]")) {
            t.Text = text;
            t.FlowDirection = FlowDirection.LeftToRight;
            t.HorizontalAlignment = HorizontalAlignment.Left;
        } else t.Text = Regex.Replace(t.Text, "(?<=IPv|HTTP |TLS )[۰-۹.]+", m => ReadFieldDigits(m.Value));
        return t;
    }
    Grid CheckTable(List<string[]> rows) {
        var table = GridOf(0,-1);
        table.Margin = new Thickness(0,4,0,4);
        var labels = new List<TextBlock>();
        var values = new List<TextBlock>();
        foreach (var row in rows) {
            table.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            table.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var label = CheckText(row[0],12,"muted");
            label.Margin = new Thickness(0,1,14,1);
            label.VerticalAlignment = VerticalAlignment.Top;
            var value = CheckText(row[1],12,"ink");
            value.Margin = new Thickness(0,1,0,1);
            value.VerticalAlignment = VerticalAlignment.Top;
            Typography.SetNumeralAlignment(value,FontNumeralAlignment.Tabular);
            Grid.SetRow(label,2*labels.Count);
            labels.Add(label);
            values.Add(value);
            Put(table,label);
            Put(table,value,1);
        }
        // Large text in a narrow window puts each value below its label.
        Action<double> adapt = width => {
            bool stack = width < 200*scale;
            for (int n = 0; n < labels.Count; n++) {
                labels[n].MaxWidth = stack ? double.PositiveInfinity : 156*scale;
                Grid.SetColumnSpan(labels[n],stack ? 2 : 1);
                Grid.SetRow(values[n],2*n+(stack ? 1 : 0));
                Grid.SetColumn(values[n],stack ? 0 : 1);
                Grid.SetColumnSpan(values[n],stack ? 2 : 1);
            }
        };
        adapt(double.PositiveInfinity);
        table.SizeChanged += (sender,args) => { if (args.WidthChanged) adapt(args.NewSize.Width); };
        return table;
    }
    // Lets Render restore the keyboard focus after the page is drawn again.
    void KeepFocus(Button b, string key) { b.Tag = key; tags[key] = b; }

    FrameworkElement InternetChecks() {
        internetPanel = new StackPanel { Margin = new Thickness(0,16,0,0) };
        DrawInternetChecks(-1, false);
        return internetPanel;
    }
    // focus names the test whose button gets the keyboard. A result that arrives while the person works elsewhere
    // does not take the focus away. Screen readers get an announcement instead.
    void DrawInternetChecks(int focus, bool always) {
        if (internetPanel == null) return;
        bool inside = internetPanel.IsKeyboardFocusWithin;
        internetPanel.Children.Clear();
        internetStepText = null;
        var note = Txt(T("Each test uses the Windows network route. Review the destination before connecting.",
            "هر آزمون از مسیر شبکهٔ ویندوز استفاده می‌کند. پیش از اتصال، مقصد را بررسی کنید."),12,"muted");
        note.Margin = new Thickness(0,0,0,10);
        internetPanel.Children.Add(note);
        var group = new StackPanel();
        internetPanel.Children.Add(new Border { Background = C("group"), CornerRadius = new CornerRadius(8),
            BorderBrush = C("line"), BorderThickness = new Thickness(1), Child = group });
        int results = 0;
        Button toFocus = null;
        foreach (int n in checkOrder) {
            int i = n;
            if (group.Children.Count > 0) group.Children.Add(new Border { Background=C("line"), Height=1, Margin=new Thickness(48,0,14,0) });
            var row = new StackPanel { Margin = new Thickness(16,12,16,12) };
            group.Children.Add(row);
            var button = CheckHeader(row,i);
            if (focus == i) toFocus = button;
            var r = internetResults[i];
            if (r != null) results++;
            // An earlier result waits until the review is closed, so that the review stays next to its button.
            if (r != null && internetRunning != i && internetPrompt != i) row.Children.Add(CheckResult(i,r,button,focus == i && !always && !inside));
            if (internetPrompt == i) row.Children.Add(CheckPrompt(i));
        }
        if (results > 1) {
            var copy = CheckButton(T("Copy all results","کپی همهٔ نتایج"),"copy",delegate {
                var reports = new List<string>();
                foreach (int n in checkOrder) if (internetResults[n] != null) reports.Add(CheckReport(n));
                try { Clipboard.SetText(String.Join(Environment.NewLine + Environment.NewLine,reports)); }
                catch (System.Runtime.InteropServices.ExternalException) { Alert(T("Clipboard is busy. Try again.","کلیپ‌بورد مشغول است. دوباره تلاش کنید.")); }
            });
            copy.HorizontalAlignment = HorizontalAlignment.Right;
            copy.Margin = new Thickness(0,10,0,0);
            internetPanel.Children.Add(copy);
        }
        if (toFocus != null && (always || inside)) toFocus.Focus();
    }
    // Title and the one button of a test. It reviews, closes the review, cancels, or offers another try.
    Button CheckHeader(StackPanel row, int i) {
        var line = GridOf(-1,0);
        line.RowDefinitions.Add(new RowDefinition { Height=GridLength.Auto });
        line.RowDefinitions.Add(new RowDefinition { Height=GridLength.Auto });
        var lead = new DockPanel();
        var glyph = Glyph(new[]{"\uE774","\uE72E","\uE896","\uE916"}[i],18,internetRunning == i ? "accent" : "muted");
        glyph.Margin = new Thickness(0,0,14,0);
        Docked(lead,glyph,Dock.Left);
        var details = new StackPanel { Margin = new Thickness(0,0,8,0) };
        details.Children.Add(Txt(CheckTitle(i),14,"ink",true));
        details.Children.Add(Txt(CheckSummary(i),12,"muted"));
        lead.Children.Add(details);
        Put(line,lead);
        Button button;
        if (internetRunning == i) {
            internetStepText = CheckText(CheckRunning(),12,"accent");
            details.Children.Add(internetStepText);
            button = CheckButton(T("Cancel","لغو"),"stop",delegate { if (internetCancel != null) internetCancel.Cancel(); });
        } else if (internetPrompt == i) {
            button = CheckButton(T("Cancel","لغو"),"cancel",delegate {
                // The second half of a double click must not close what the first half opened.
                if (unchecked(Environment.TickCount - internetOpened) < 400) return;
                internetPrompt = -1;
                DrawInternetChecks(i,true);
            });
        } else {
            button = CheckButton(internetResults[i] == null ? T("Review test","مرور آزمون") : T("Try again","تلاش مجدد"),i.ToString(),delegate {
                internetPrompt = i;
                internetOpened = Environment.TickCount;
                DrawInternetChecks(i,true);
            });
            button.IsEnabled = internetRunning < 0;
        }
        AutomationProperties.SetName(button,CheckTitle(i)+" · "+AutomationProperties.GetName(button));
        KeepFocus(button,"network.check."+i);
        Put(line,button,1);
        line.SizeChanged+=(sender,args)=>{
            bool wrap=args.NewSize.Width<480*scale;
            Grid.SetColumn(button,wrap?0:1);Grid.SetRow(button,wrap?1:0);
            button.HorizontalAlignment=wrap?HorizontalAlignment.Left:HorizontalAlignment.Right;
            button.Margin=wrap?new Thickness(32,8,0,0):new Thickness(2);
        };
        row.Children.Add(line);
        return button;
    }
    FrameworkElement CheckPrompt(int i) {
        var confirm = new StackPanel { Margin=new Thickness(32,10,0,0) };
        confirm.Children.Add(CheckTable(CheckReview(i)));
        confirm.Children.Add(Txt(CheckPrivacy(i),12,"muted"));
        var start = CheckButton(T("Run once","اجرای یک‌باره"),"run."+i,()=>StartInternetCheck(i),true);
        start.HorizontalAlignment = HorizontalAlignment.Left;
        start.Margin = new Thickness(0,10,0,0);
        AutomationProperties.SetHelpText(start,CheckPrivacy(i));
        KeepFocus(start,"network.run."+i);
        confirm.Children.Add(start);
        confirm.Loaded += delegate { confirm.BringIntoView(); };
        return confirm;
    }
    FrameworkElement CheckResult(int i, ProbeResult r, Button button, bool announce) {
        var box = new StackPanel { Margin=new Thickness(32,8,0,0) };
        string message = CheckMessage(i,r), meaning = CheckMeaning(i,r);
        var top = new DockPanel();
        var copy = ButtonFor(new D{{"copy",CheckReport(i)},{"label",T("Copy result","کپی نتیجه")},{"icon","\uE8C8"}});
        AutomationProperties.SetAutomationId(copy,"network.check.copy."+i);
        AutomationProperties.SetName(copy,CheckTitle(i)+" · "+T("Copy result","کپی نتیجه"));
        KeepFocus(copy,"network.copy."+i);
        copy.VerticalAlignment = VerticalAlignment.Top;
        Docked(top,copy,Dock.Right);
        var time = Txt(r.Time.ToString("HH:mm:ss",CultureInfo.InvariantCulture),12,"muted");
        var headline = CheckText(message,14,r.Error == null ? "ok" : r.Error == "cancel" ? "muted" : r.Error == "proxied" ? "warning" : "error",true);
        var labels = new StackPanel();
        labels.Children.Add(headline);
        labels.Children.Add(time);
        top.Children.Add(labels);
        box.Children.Add(top);
        var rows = CheckDetails(i,r);
        if (rows.Count > 0) box.Children.Add(CheckTable(rows));
        foreach (string text in CheckNotes(i,r)) {
            var hint = CheckText(text,12,"warning");
            hint.Margin = new Thickness(0,2,0,2);
            box.Children.Add(hint);
        }
        if (meaning != "") {
            var shows = CheckText(T("What this shows: ","معنی این نتیجه: ") + meaning,12,"muted");
            shows.Margin = new Thickness(0,2,0,0);
            box.Children.Add(shows);
        }
        AutomationProperties.SetHelpText(button,message+". "+meaning);
        if (announce) {
            AutomationProperties.SetLiveSetting(headline,AutomationLiveSetting.Polite);
            headline.Loaded += delegate {
                var peer = UIElementAutomationPeer.CreatePeerForElement(headline);
                if (peer != null) peer.RaiseAutomationEvent(AutomationEvents.LiveRegionChanged);
            };
        }
        return box;
    }
}
}
