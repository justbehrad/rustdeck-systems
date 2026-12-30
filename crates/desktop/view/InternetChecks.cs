using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Net;
using System.Net.Cache;
using System.Net.Sockets;

using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;

namespace RustDeck {
public partial class View {
    // All checks are opt-in. The only reachable targets are literals in CheckNetwork.
    // No interface identifiers, local addresses, cookies, or stored credentials are sent.
    const string MicrosoftHost = "www.microsoft.com";
    const string DownloadHost = "speed.cloudflare.com";
    const int TestBytes = 5000000;
    sealed class InternetResult {
        public double Milliseconds;
        public int Count, Http;
        public string Error;
        public DateTime Time = DateTime.Now;
    }
    readonly InternetResult[] internetResults = new InternetResult[3];
    int internetPrompt = -1, internetRunning = -1;
    StackPanel internetPanel;
    CancellationTokenSource internetCancel;

    static InternetResult CheckNetwork(int id, CancellationToken token) {
        try {
            token.ThrowIfCancellationRequested();
            var sw = Stopwatch.StartNew();
            if (id == 0) {
                // The system resolver can use its existing local cache. It exposes no
                // cancellation on Framework, so the caller also enforces a UI deadline.
                IPAddress[] answers = Dns.GetHostAddresses(MicrosoftHost);
                return new InternetResult { Count = answers.Length, Milliseconds = sw.Elapsed.TotalMilliseconds,
                                            Error = answers.Length == 0 ? "dns" : null };
            }
            if (id != 1 && id != 2) throw new ArgumentOutOfRangeException("id");
            string url = id == 1 ? "https://" + MicrosoftHost + "/" :
                "https://" + DownloadHost + "/__down?bytes=" + TestBytes.ToString(CultureInfo.InvariantCulture);
            // Use Windows TLS defaults inside this application on older CLR hosts.
            AppContext.SetSwitch("Switch.System.Net.DontEnableSystemDefaultTlsVersions", false);
            AppContext.SetSwitch("Switch.System.Net.DontEnableSchUseStrongCrypto", false);
            var req = (HttpWebRequest)WebRequest.Create(url);
            req.Method = id == 1 ? "HEAD" : "GET";
            req.UseDefaultCredentials = false;
            req.AllowAutoRedirect = false;
            req.KeepAlive = false;
            req.MaximumResponseHeadersLength = 64;
            req.CachePolicy = new RequestCachePolicy(RequestCacheLevel.NoCacheNoStore);
            req.Timeout = id == 1 ? 9000 : 24000;
            req.ReadWriteTimeout = 7000;
            // HttpWebRequest uses normal certificate validation. Redirects are not followed.
            using (token.Register(req.Abort)) {
                token.ThrowIfCancellationRequested();
                sw.Restart();
                using (var response = (HttpWebResponse)req.GetResponse()) {
                    int status = (int)response.StatusCode;
                    if (id == 1)
                        return new InternetResult { Http = status, Milliseconds = sw.Elapsed.TotalMilliseconds };
                    if (status != 200 || (response.ContentLength >= 0 && response.ContentLength != TestBytes)
                        || !String.IsNullOrEmpty(response.ContentEncoding))
                        return new InternetResult { Error = "payload", Http = status };
                    int count = 0;
                    var buffer = new byte[32768];
                    using (var stream = response.GetResponseStream()) {
                        while (count < TestBytes) {
                            token.ThrowIfCancellationRequested();
                            int n = stream.Read(buffer, 0, Math.Min(TestBytes - count, buffer.Length));
                            if (n == 0) break;
                            count += n;
                        }
                        sw.Stop();
                    }
                    return new InternetResult { Count = count, Milliseconds = sw.Elapsed.TotalMilliseconds,
                        Error = count == TestBytes && sw.ElapsedTicks > 0 ? null : "payload" };
                }
            }
        } catch (WebException e) {
            var http = e.Response as HttpWebResponse;
            int code = http == null ? 0 : (int)http.StatusCode;
            if (e.Response != null) e.Response.Close();
            switch (e.Status) {
                case WebExceptionStatus.Timeout: return new InternetResult { Error = "timeout" };
                case WebExceptionStatus.NameResolutionFailure: return new InternetResult { Error = "dns" };
                case WebExceptionStatus.TrustFailure:
                case WebExceptionStatus.SecureChannelFailure: return new InternetResult { Error = "tls" };
                default: return new InternetResult { Http = code, Error = code > 0 ? "http" : "failed" };
            }
        } catch (SocketException) { return new InternetResult { Error = "dns" }; }
        catch (OperationCanceledException) { return new InternetResult { Error = "cancel" }; }
        catch (Exception) { return new InternetResult { Error = "failed" }; }
    }

    string CheckTitle(int i) {
        if (i == 0) return T("DNS lookup", "زمان پاسخ DNS");
        if (i == 1) return T("Secure connection", "اتصال امن HTTPS");
        return T("Download speed", "سرعت دانلود");
    }
    string CheckMessage(int i, InternetResult result) {
        switch (result.Error) {
            case "dns": return T("No address returned. Check DNS and your connection.", "نشانی پیدا نشد. اتصال و DNS را بررسی کنید.");
            case "tls": return T("Secure connection failed. Check your system clock and network.", "اتصال امن برقرار نشد. ساعت سیستم و شبکه را بررسی کنید.");
            case "timeout": return T("Timed out. Check the connection and try again.", "مهلت تمام شد. اتصال را بررسی و دوباره تلاش کنید.");
            case "payload": return T("The sample was incomplete or unexpected. Try again later.", "دادهٔ آزمون ناقص یا غیرمنتظره بود. بعداً دوباره امتحان کنید.");
            case "cancel": return T("Canceled", "لغو شد");
            case "http": return "HTTP " + result.Http + T(" · Request declined. Try again later.", " · درخواست پذیرفته نشد. بعداً دوباره امتحان کنید.");
            case "failed": return T("Check your connection or proxy and try again.", "اتصال یا پراکسی را بررسی و دوباره تلاش کنید.");
        }
        var ms = result.Milliseconds.ToString("0.0", CultureInfo.InvariantCulture) + T(" ms", " میلی‌ثانیه");
        if (i == 0) return ms + "  ·  " + result.Count + T(result.Count == 1 ? " address" : " addresses", " نشانی");
        if (i == 1) return ms + "  ·  HTTP " + result.Http + T("  ·  TLS verified", "  ·  تأیید TLS");
        var rate = result.Count * 8.0 / (1000.0 * result.Milliseconds);
        return rate.ToString("0.00", CultureInfo.InvariantCulture) + T(" Mbps  ·  5 MB in ", " مگابیت بر ثانیه  ·  ۵ مگابایت در ") +
            (result.Milliseconds / 1000).ToString("0.00", CultureInfo.InvariantCulture) + T(" s", " ثانیه");
    }

    void StopInternetChecks() {
        var old = internetCancel;
        internetCancel = null;
        if (old != null) old.Cancel();
        internetPrompt = internetRunning = -1;
        internetPanel = null;
    }
    async void StartInternetCheck(int i) {
        if (internetRunning >= 0 || internetPrompt != i || internetPanel == null) return;
        internetRunning = i;
        internetPrompt = -1;
        using (var source = new CancellationTokenSource()) {
            internetCancel = source;
            DrawInternetChecks(i);
            var token = source.Token;
            var timeout = Task.Delay(i == 2 ? 25000 : 10000, token);
            var check = Task.Run(() => CheckNetwork(i, token));
            var completed = await Task.WhenAny(check, timeout);
            if (internetCancel != source) return;
            bool canceled = token.IsCancellationRequested;
            source.Cancel();
            internetResults[i] = canceled ? new InternetResult { Error = "cancel" } :
                completed == check ? await check : new InternetResult { Error = "timeout" };
            internetCancel = null;
            internetRunning = -1;
            DrawInternetChecks(i);
        }
    }
    Button CheckButton(string caption, string key, Action action, bool primary = false) {
        var spec = Spec("",caption);
        spec["primary"] = primary;
        var b = ButtonFor(spec);
        AutomationProperties.SetAutomationId(b, "network.check." + key);
        b.Click += delegate { action(); };
        return b;
    }
    FrameworkElement InternetChecks() {
        internetPanel = new StackPanel { Margin = new Thickness(0,16,0,0) };
        DrawInternetChecks(-1);
        return internetPanel;
    }
    void DrawInternetChecks(int focus) {
        if (internetPanel == null) return;
        internetPanel.Children.Clear();
        var note = Txt(T("Each test uses the Windows network route. Review the destination before connecting.",
            "هر آزمون از مسیر شبکهٔ ویندوز استفاده می‌کند. پیش از اتصال، مقصد را بررسی کنید."),12,"muted");
        note.Margin = new Thickness(0,0,0,10);
        internetPanel.Children.Add(note);
        var group = new StackPanel();
        internetPanel.Children.Add(new Border { Background = C("group"), CornerRadius = new CornerRadius(8),
            BorderBrush = C("line"), BorderThickness = new Thickness(1), Child = group });
        var report = new List<string>();
        Button toFocus = null;
        for (int n=0; n<3; n++) {
            int i = n;
            if (i>0) group.Children.Add(new Border { Background=C("line"), Height=1, Margin=new Thickness(48,0,14,0) });
            var r = internetResults[i];
            var row = new StackPanel { Margin = new Thickness(16,12,16,12) };
            group.Children.Add(row);
            var line = GridOf(-1,0);
            line.RowDefinitions.Add(new RowDefinition { Height=GridLength.Auto });
            line.RowDefinitions.Add(new RowDefinition { Height=GridLength.Auto });
            var lead = new DockPanel();
            var glyph = Glyph(new[]{"\uE774","\uE72E","\uE896"}[i],18,internetRunning == i ? "accent" : "muted");
            glyph.Margin = new Thickness(0,0,14,0);
            Docked(lead,glyph,Dock.Left);
            var details = new StackPanel { Margin = new Thickness(0,0,8,0) };
            details.Children.Add(Txt(CheckTitle(i),14,"ink",true));
            string sub = i==0 ? T("Windows resolver time, including cached replies.", "زمان پاسخ ویندوز با احتساب نتایج ذخیره‌شده.") :
                i==1 ? T("Time to HTTPS headers, including connection setup.", "زمان دریافت سرآیند HTTPS با احتساب برقراری اتصال.") :
                T("One 5 MB sample including connection setup. Speed can vary.", "یک نمونهٔ ۵ مگابایتی با احتساب زمان اتصال. سرعت ممکن است تغییر کند.");
            details.Children.Add(Txt(sub,12,"muted"));
            lead.Children.Add(details);
            Put(line,lead);
            Button button;
            if (internetRunning==i) {
                details.Children.Add(Txt(T("Checking…","در حال بررسی…"),12,"accent"));
                button=CheckButton(T("Cancel","لغو"),"stop",delegate { if(internetCancel!=null)internetCancel.Cancel(); });
            } else if (internetPrompt==i) {
                button=CheckButton(T("Cancel","لغو"),"cancel",delegate {internetPrompt=-1;DrawInternetChecks(i);});
            } else {
                button=CheckButton(r==null?T("Review test","مرور آزمون"):T("Try again","تلاش مجدد"),i.ToString(),
                    delegate {internetPrompt=i;DrawInternetChecks(i);});
                button.IsEnabled = internetRunning < 0;
            }
            AutomationProperties.SetName(button,CheckTitle(i)+" · "+AutomationProperties.GetName(button));
            if (focus==i) toFocus=button;
            Put(line,button,1);
            line.SizeChanged+=(sender,args)=>{
                bool wrap=args.NewSize.Width<480*scale;
                Grid.SetColumn(button,wrap?0:1);Grid.SetRow(button,wrap?1:0);
                button.HorizontalAlignment=wrap?HorizontalAlignment.Left:HorizontalAlignment.Right;
                button.Margin=wrap?new Thickness(32,8,0,0):new Thickness(2);
            };
            row.Children.Add(line);
            if (r!=null && internetRunning!=i) {
                string text=r.Time.ToString("HH:mm:ss", CultureInfo.InvariantCulture)+"  ·  "+CheckMessage(i,r);
                report.Add(CheckTitle(i)+"  ·  "+(i==2?DownloadHost:MicrosoftHost)+"  ·  "+text);
                var result=Txt(text,13,r.Error==null?"ok":r.Error=="cancel"?"muted":"error",true);
                result.Margin=new Thickness(32,6,0,0);
                AutomationProperties.SetHelpText(button,text);
                row.Children.Add(result);
            }
            if (internetPrompt==i) {
                var confirm=new StackPanel { Margin=new Thickness(32,10,0,0) };
                var domain=Txt(i==0?MicrosoftHost:i==1?"https://www.microsoft.com/":"https://speed.cloudflare.com/__down?bytes=5000000",12,"ink",true);
                domain.FlowDirection=FlowDirection.LeftToRight;domain.HorizontalAlignment=HorizontalAlignment.Left;
                confirm.Children.Add(domain);
                string msg=i==0?T("Windows may send this name to your DNS resolver. The resolver can see the source IP. Canceling stops the wait, but a lookup may finish.",
                    "ویندوز ممکن است این نام را برای سرویس DNS بفرستد. سرویس می‌تواند نشانی IP مبدأ را ببیند. با لغو، انتظار پایان می‌یابد ولی ممکن است درخواست کامل شود.") :
                    i==1?T("Request headers only. Microsoft can see your public IP and request. No page content is downloaded.",
                    "فقط سرآیند درخواست می‌شود. مایکروسافت می‌تواند IP عمومی و درخواست را ببیند. محتوای صفحه دریافت نمی‌شود.") :
                    T("Download 5 MB plus network overhead. Cloudflare can see your public IP and request. Data charges may apply.",
                    "۵ مگابایت به همراه سربار شبکه دریافت می‌شود. کلادفلر می‌تواند IP عمومی و درخواست را ببیند. ممکن است هزینهٔ اینترنت داشته باشد.");
                confirm.Children.Add(Txt(msg,13,"muted"));
                var start=CheckButton(T("Run once","اجرای یک‌باره"),"run."+i,()=>StartInternetCheck(i),true);
                start.HorizontalAlignment=HorizontalAlignment.Left;start.Margin=new Thickness(0,10,0,0);
                confirm.Children.Add(start);
                row.Children.Add(confirm);
            }
        }
        if (report.Count>0) {
            var copy=CheckButton(T("Copy results","کپی نتایج"),"copy",delegate{
                try {Clipboard.SetText(String.Join(Environment.NewLine,report));}
                catch(System.Runtime.InteropServices.ExternalException){Alert(T("Clipboard is busy. Try again.","کلیپ‌بورد مشغول است. دوباره تلاش کنید."));}
            });
            copy.HorizontalAlignment=HorizontalAlignment.Right;copy.Margin=new Thickness(0,10,0,0);
            internetPanel.Children.Add(copy);
        }
        if (toFocus!=null) toFocus.Focus();
    }
}
}

