using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Net.Cache;
using System.Net.Security;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Security.Authentication;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;

namespace RustDeck {
/// Limits of one test. Times are milliseconds and sizes are bytes.
/// Each stage has a limit of its own and Total covers all stages together.
sealed class ProbeLimits {
    public int Search = 4000, Lookup = 8000, Connect = 4000, Handshake = 6000, Answer = 6000, Transfer = 24000;
    public int Total = 15000;
    /// The header of the answer, and everything a server may send except requested content.
    public int Header = 32768, Received = 90000;
}

/// What one test found. Times are milliseconds, and -1 means that the test did not get that far.
/// It holds address families but never an address, so a person can copy and share it.
sealed class ProbeResult {
    /// Null after a complete test. Otherwise name, dns, unreachable, refused, denied, timeout, closed, mismatch,
    /// expired, untrusted, tls, answer, http, payload, proxy, login, proxied, cancel or failed.
    public string Error;
    /// Where an incomplete test ended: search, lookup, connect, tls, answer or transfer.
    public string Stage;
    public double Search = -1, Lookup = -1, Connect = -1, Handshake = -1, Answer = -1, Transfer = -1, Total = -1;
    /// The time this test is about: the total, the median, or for a download only the transfer.
    public double Milliseconds;
    /// Addresses found, connections answered, or bytes that arrived within Milliseconds.
    public int Count;
    public int Http, IPv4, IPv6, Missed;
    public string Tls, Family, MissedFamily;
    public bool Proxied, Redirect;
    /// Repeated connections in their order, with -1 for each one that got no answer.
    public readonly List<double> Samples = new List<double>();
    public DateTime Time = DateTime.Now;
}

static class ProbeStats {
    public static double[] Answered(IEnumerable<double> samples) {
        var list = new List<double>();
        foreach (double n in samples) if (n >= 0) list.Add(n);
        list.Sort();
        return list.ToArray();
    }
    /// Nearest rank. It is always a measured value. Below 20 samples the 95th percentile is the slowest one.
    public static double Rank(IEnumerable<double> samples, int percent) {
        var sorted = Answered(samples);
        return sorted.Length == 0 ? -1 : sorted[Math.Max(1, (percent * sorted.Length + 99) / 100) - 1];
    }
    public static double Median(IEnumerable<double> samples) {
        var sorted = Answered(samples);
        int n = sorted.Length;
        return n == 0 ? -1 : (sorted[(n - 1) / 2] + sorted[n / 2]) / 2;
    }
    /// Median absolute difference between neighbours. A lost sample has no difference to its neighbours.
    public static double Variation(IList<double> samples) {
        var steps = new List<double>();
        for (int i = 1; i < samples.Count; i++)
            if (samples[i] >= 0 && samples[i - 1] >= 0) steps.Add(Math.Abs(samples[i] - samples[i - 1]));
        return Median(steps);
    }
}

/// One connection test. The caller names the destination and starts it. The test runs on the calling thread,
/// never throws, and closes its socket before it returns. Nothing runs before or after it.
sealed class NetProbe {
    sealed class Ended : Exception { }

    readonly string host;
    readonly int port;
    readonly ProbeLimits limits;
    readonly CancellationToken token;
    readonly Stopwatch clock = new Stopwatch();
    string stage = "", fault, verdict;
    double entered, deadline, started;
    long received, allowed;
    bool serverClosed;
    Socket socket;
    IWebProxy proxy;

    public NetProbe(string host, int port, ProbeLimits limits, CancellationToken token) {
        this.host = host;
        this.port = port;
        this.limits = limits;
        this.token = token;
    }
    /// Called on the test's thread with the stage, and with a percentage or the number of finished connections.
    public Action<string, int> Progress { get; set; }

    // The next three replace Windows in tests with local servers. The application never sets them.
    public IWebProxy Proxy { get; set; }
    public Func<string, Func<WaitHandle, bool>, IPAddress[]> Resolver { get; set; }
    /// Accepts a certificate whose issuer is unknown. Its name and its dates are still checked.
    public Func<X509Certificate, bool> TestIssuer { get; set; }

    /// Asks the Windows resolver for the addresses of the host.
    public ProbeResult Lookup() {
        return Run(delegate(ProbeResult r) {
            r.Count = Find(r).Length;
            r.Milliseconds = r.Lookup;
        });
    }

    /// Opens one connection, checks the certificate like Windows does, and reads the header that answers HEAD.
    public ProbeResult Https(string path) {
        return Run(delegate(ProbeResult r) {
            if (!Direct(r, path)) Through("HEAD", path, 0, r);
            else using (var s = Secure(r)) Ask(s, "HEAD", path, r);
            r.Milliseconds = r.Total = Now - started;
        });
    }

    /// Downloads a sample of known size and counts every byte. The wait for the answer and the transfer are timed apart.
    public ProbeResult Download(string path, int bytes) {
        return Run(delegate(ProbeResult r) {
            allowed = bytes + bytes / 16L + limits.Received;
            if (!Direct(r, path)) Through("GET", path, bytes, r);
            else using (var s = Secure(r)) Receive(s, Ask(s, "GET", path, r), bytes, r);
            r.Total = Now - started;
        });
    }

    /// Opens and closes TCP connections one after another and times each one. No data is sent over them.
    public ProbeResult Latency(int count, int gap) {
        return Run(delegate(ProbeResult r) {
            // A proxy would open these connections for us. Going around it is not ours to decide.
            if (!Direct(r, "/")) throw Stop("proxied");
            var order = Order(Find(r));
            int at = 0;
            double next = 0;
            string reason = null;
            for (int i = 0; i < count; i++) {
                for (double rest; (rest = next - Now) > 0;)
                    if (token.WaitHandle.WaitOne((int)Math.Ceiling(rest))) throw Stop("cancel");
                if (Now >= limits.Total) break;
                try {
                    Enter("connect", limits.Connect);
                    next = entered + gap;
                    using (Dial(order[at])) r.Samples.Add(Spent);
                    r.Family = Family(order[at]);
                    r.Count++;
                } catch (Exception e) {
                    reason = Worse(reason, Recover(e));
                    r.Samples.Add(-1);
                    // Until something answers, the next attempt goes to the next address.
                    if (r.Count == 0 && at + 1 < order.Count) Miss(r, order[at++]);
                }
                Tell(i + 1);
            }
            if (r.Count == 0) throw Stop(reason ?? "timeout");
            r.Milliseconds = ProbeStats.Median(r.Samples);
        });
    }

    ProbeResult Run(Action<ProbeResult> test) {
        // Use the TLS versions Windows allows. A host that names no .NET version would offer only old ones.
        AppContext.SetSwitch("Switch.System.Net.DontEnableSystemDefaultTlsVersions", false);
        AppContext.SetSwitch("Switch.System.Net.DontEnableSchUseStrongCrypto", false);
        var r = new ProbeResult();
        allowed = limits.Received;
        clock.Start();
        try { test(r); }
        catch (Exception e) { r.Error = Explain(e); r.Stage = stage; }
        finally { if (socket != null) socket.Close(); }
        if (r.Total < 0) r.Total = Now - started;
        r.Time = DateTime.Now;
        return r;
    }

    // Time and cancellation. Every wait below goes through Left.
    double Now { get { return clock.Elapsed.TotalMilliseconds; } }
    double Spent { get { return Now - entered; } }
    void Tell(int amount) { if (Progress != null) Progress(stage, amount); }
    Exception Stop(string code) { fault = code; return new Ended(); }
    void Enter(string name, int limit) {
        bool changed = stage != name;
        stage = name;
        entered = Now;
        deadline = Math.Min(entered + limit, limits.Total);
        Left();
        if (changed) Tell(0);
    }
    int Left() {
        if (token.IsCancellationRequested) throw Stop("cancel");
        double left = deadline - Now;
        if (left <= 0) throw Stop("timeout");
        return (int)Math.Ceiling(left);
    }
    bool Arrived(WaitHandle done) { return WaitHandle.WaitAny(new[] { done, token.WaitHandle }, Left()) == 0; }

    // Waits until the socket can be used. Nothing stays pending, and short slices make a cancel quick
    // without closing the socket from another thread.
    void Ready(Socket s, bool write) {
        for (;;) {
            var list = new List<Socket> { s };
            Socket.Select(write ? null : list, write ? list : null, null, 1000 * Math.Min(40, Left()));
            if (list.Count > 0) return;
        }
    }

    string Address { get { return port == 443 ? host : host + ":" + port; } }

    // True if Windows reaches the host without a proxy. Otherwise our own socket would test a different route.
    bool Direct(ProbeResult r, string path) {
        Enter("search", limits.Search);
        proxy = Proxy ?? WebRequest.GetSystemWebProxy();
        var target = new Uri("https://" + Address + path);
        // Windows may look for a proxy script here. That cannot be interrupted, so it has a thread of its own,
        // which ends when Windows gives up.
        var ask = Task.Run(() => proxy.IsBypassed(target));
        if (!ask.Wait(Left(), token)) throw Stop("timeout");
        r.Search = Spent;
        started = Now;
        return ask.Result;
    }

    IPAddress[] Find(ProbeResult r) {
        Enter("lookup", limits.Lookup);
        IPAddress literal;
        IPAddress[] found;
        try {
            found = IPAddress.TryParse(host, out literal) ? new[] { literal } :
                Resolver != null ? Resolver(host, Arrived) : Names.Find(host, Arrived);
        } catch (SocketException e) {
            if (e.SocketErrorCode == SocketError.HostNotFound && Resolver == null && DnsFailed()) throw Stop("dns");
            throw;
        }
        if (found == null) { Left(); throw Stop("timeout"); }
        r.Lookup = Spent;
        foreach (var a in found) if (a.AddressFamily == AddressFamily.InterNetworkV6) r.IPv6++; else r.IPv4++;
        if (found.Length == 0) throw Stop("name");
        return found;
    }

    // Winsock reports a missing name, a failing DNS server and a refusing one with the same number. The DNS client
    // tells them apart. This asks for the same name again, on a thread that ends when Windows gives up.
    bool DnsFailed() {
        var ask = Task.Run(() => Names.Status(host));
        if (!ask.Wait(Left(), token)) throw Stop("timeout");
        // No such name and no address for it are answers. A failing, refusing, silent or missing server is not.
        return ask.Result == 9002 || ask.Result == 9005 || ask.Result == 1460 || ask.Result == 9852;
    }

    static string Family(IPAddress a) { return a.AddressFamily == AddressFamily.InterNetworkV6 ? "IPv6" : "IPv4"; }
    static void Miss(ProbeResult r, IPAddress a) {
        r.Missed++;
        r.MissedFamily = r.MissedFamily ?? Family(a);
    }
    // Windows puts the preferred address first. The other family comes next, because one broken family
    // is the usual reason for an address that does not answer.
    static List<IPAddress> Order(IPAddress[] found) {
        var order = new List<IPAddress> { found[0] };
        foreach (var a in found) if (a.AddressFamily != found[0].AddressFamily) { order.Add(a); break; }
        foreach (var a in found) if (order.Count < 3 && !order.Contains(a)) order.Add(a);
        return order;
    }

    // One attempt. It returns a connected socket or leaves none.
    Socket Dial(IPAddress address) {
        var s = new Socket(address.AddressFamily, SocketType.Stream, ProtocolType.Tcp);
        try {
            s.NoDelay = true;
            s.Blocking = false;
            try { s.Connect(new IPEndPoint(address, port)); return s; }
            catch (SocketException e) {
                if (e.SocketErrorCode != SocketError.WouldBlock && e.SocketErrorCode != SocketError.InProgress) throw;
            }
            for (;;) {
                var open = new List<Socket> { s };
                var failed = new List<Socket> { s };
                Socket.Select(null, open, failed, 1000 * Math.Min(40, Left()));
                if (open.Count + failed.Count == 0) continue;
                int code = (int)s.GetSocketOption(SocketOptionLevel.Socket, SocketOptionName.Error);
                if (code != 0 || open.Count == 0) throw new SocketException(code);
                return s;
            }
        } catch { s.Close(); throw; }
    }

    void Reach(ProbeResult r) {
        var order = Order(Find(r));
        double begun = Now;
        string reason = null;
        foreach (var address in order) {
            Enter("connect", limits.Connect);
            try { socket = Dial(address); }
            catch (Exception e) {
                reason = Worse(reason, Recover(e));
                Miss(r, address);
                continue;
            }
            r.Connect = Now - begun;
            r.Family = Family(address);
            return;
        }
        throw Stop(reason);
    }
    // An address without a route says less than an address that refused or stayed silent.
    static string Worse(string first, string next) { return first == null || first == "unreachable" ? next : first; }
    // Goes on after a failed attempt, but not after a cancel.
    string Recover(Exception e) {
        string code = Explain(e);
        if (code == "cancel") throw Stop(code);
        fault = null;
        return code;
    }

    SslStream Secure(ProbeResult r) {
        Reach(r);
        Enter("tls", limits.Handshake);
        var s = new SslStream(new Wire(this, socket), false, Trusted);
        try {
            // The system's TLS versions, no client certificate, and no revocation request to a third party.
            s.AuthenticateAsClient(host);
            r.Handshake = Spent;
            switch ((int)s.SslProtocol) {
                case 12288: r.Tls = "TLS 1.3"; break;
                case 3072: r.Tls = "TLS 1.2"; break;
                case 768: r.Tls = "TLS 1.1"; break;
                case 192: r.Tls = "TLS 1.0"; break;
                default: r.Tls = "TLS"; break;
            }
            return s;
        } catch { s.Dispose(); throw; }
    }

    // Windows has already judged the certificate. This keeps the reason and never turns a no into a yes.
    bool Trusted(object sender, X509Certificate certificate, X509Chain chain, SslPolicyErrors errors) {
        verdict = Judge(certificate, chain, errors);
        if (verdict == "untrusted" && TestIssuer != null && TestIssuer(certificate)) verdict = null;
        return verdict == null;
    }
    static string Judge(X509Certificate certificate, X509Chain chain, SslPolicyErrors errors) {
        if (errors == SslPolicyErrors.None) return null;
        if (certificate == null || (errors & SslPolicyErrors.RemoteCertificateNotAvailable) != 0) return "tls";
        if ((errors & SslPolicyErrors.RemoteCertificateNameMismatch) != 0) return "mismatch";
        var c = new X509Certificate2(certificate);
        bool dated = DateTime.Now < c.NotBefore || DateTime.Now > c.NotAfter;
        if (chain != null) foreach (var s in chain.ChainStatus) dated |= (s.Status & X509ChainStatusFlags.NotTimeValid) != 0;
        return dated ? "expired" : "untrusted";
    }

    sealed class Reply {
        public int Status, Start, Have;
        public byte[] Bytes;
        public readonly Dictionary<string, string> Fields = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        public string Field(string name) { string v; return Fields.TryGetValue(name, out v) ? v : ""; }
    }

    // One request without cookies, credentials or anything that names this program. Reads no more than the header limit.
    Reply Ask(Stream s, string verb, string path, ProbeResult r) {
        Enter("answer", limits.Answer);
        var ask = Encoding.ASCII.GetBytes(verb + " " + path + " HTTP/1.1\r\nHost: " + Address + "\r\nConnection: close\r\n\r\n");
        s.Write(ask, 0, ask.Length);
        s.Flush();
        var a = new Reply { Bytes = new byte[limits.Header] };
        for (;;) {
            int end = HeaderEnd(a);
            if (end < 0) {
                if (a.Have == a.Bytes.Length) throw Stop("answer");
                int n = s.Read(a.Bytes, a.Have, a.Bytes.Length - a.Have);
                if (n == 0) throw Stop("closed");
                if (a.Have == 0) r.Answer = Spent;
                a.Have += n;
                continue;
            }
            Parse(a, Encoding.ASCII.GetString(a.Bytes, a.Start, end - a.Start));
            a.Start = end;
            if (a.Status < 200 && a.Status != 101) continue;    // An interim answer. The real one follows.
            r.Http = a.Status;
            r.Redirect = a.Status >= 300 && a.Status < 400 && a.Field("Location") != "";
            return a;
        }
    }
    int HeaderEnd(Reply a) {
        const string start = "HTTP/1.";
        for (int i = 0; i < start.Length && a.Start + i < a.Have; i++)
            if (a.Bytes[a.Start + i] != start[i]) throw Stop("answer");
        for (int i = a.Start + 3; i < a.Have; i++)
            if (a.Bytes[i] == '\n' && a.Bytes[i - 1] == '\r' && a.Bytes[i - 2] == '\n' && a.Bytes[i - 3] == '\r') return i + 1;
        return -1;
    }
    void Parse(Reply a, string header) {
        var lines = header.Split(new[] { "\r\n" }, StringSplitOptions.RemoveEmptyEntries);
        var first = Regex.Match(lines[0], @"\AHTTP/1\.[01] ([1-5][0-9]{2})(?: |\z)");
        if (!first.Success) throw Stop("answer");
        a.Status = Int32.Parse(first.Groups[1].Value);
        a.Fields.Clear();
        for (int i = 1; i < lines.Length; i++) {
            int colon = lines[i].IndexOf(':');
            if (colon <= 0) throw Stop("answer");
            string name = lines[i].Substring(0, colon), value = lines[i].Substring(colon + 1).Trim();
            a.Fields[name] = a.Fields.ContainsKey(name) ? a.Fields[name] + "," + value : value;
        }
    }

    void Receive(Stream s, Reply a, int bytes, ProbeResult r) {
        if (a.Status != 200) throw Stop("http");
        string length = a.Field("Content-Length"), coding = a.Field("Transfer-Encoding");
        if (a.Field("Content-Encoding") != "" || length != "" && length != bytes.ToString() ||
            coding != "" && !coding.Equals("chunked", StringComparison.OrdinalIgnoreCase)) throw Stop("payload");
        var chunks = coding == "" ? null : new Chunks();
        Func<byte[], int, int, int> content = (b, from, to) => {
            int n = chunks == null ? to - from : chunks.Content(b, from, to);
            if (n < 0) throw Stop("payload");
            return n;
        };
        var buffer = new byte[65536];
        Count(content(a.Bytes, a.Start, a.Have), bytes, r, delegate(int total) {
            for (int n = 0; n == 0;) {
                if (chunks != null ? chunks.Finished : length != "" && total >= bytes) return 0;
                int read = s.Read(buffer, 0, buffer.Length);
                if (read == 0) return 0;
                n = content(buffer, 0, read);
                if (n > 0) return n;
            }
            return 0;
        });
        if (chunks != null && !chunks.Finished) throw Stop("payload");
    }

    // Counts content until next returns 0. What arrived together with the header counts for the size but not for the
    // speed, because the clock starts after it. A sample of any other size than the requested one is no result.
    void Count(int early, int bytes, ProbeResult r, Func<int, int> next) {
        Enter("transfer", limits.Transfer);
        int total = early, tenths = 0;
        for (;;) {
            r.Count = total;
            if (total > bytes) throw Stop("payload");
            if (total * 10L / bytes > tenths) Tell(10 * (tenths = (int)(total * 10L / bytes)));
            Left();
            int n = next(total);
            if (n == 0) break;
            total += n;
            r.Transfer = Spent;
        }
        if (total != bytes || r.Transfer <= 0) throw Stop("payload");
        r.Count = total - early;
        r.Milliseconds = r.Transfer;
    }

    // The same request through the proxy Windows uses for this host. Its single stages stay hidden from us.
    void Through(string verb, string path, int bytes, ProbeResult r) {
        r.Proxied = true;
        Enter("answer", limits.Total);
        var q = (HttpWebRequest)WebRequest.Create(new Uri("https://" + Address + path));
        q.Method = verb;
        q.Proxy = proxy;
        q.UseDefaultCredentials = false;
        q.AllowAutoRedirect = false;
        q.KeepAlive = false;
        q.MaximumResponseHeadersLength = limits.Header / 1024;
        q.CachePolicy = new RequestCachePolicy(RequestCacheLevel.NoCacheNoStore);
        q.ServerCertificateValidationCallback = Trusted;
        q.Timeout = q.ReadWriteTimeout = Left();
        using (var late = CancellationTokenSource.CreateLinkedTokenSource(token))
        using (late.Token.Register(delegate { try { q.Abort(); } catch (Exception) { } })) {
            late.CancelAfter(Left());
            try {
                using (var a = (HttpWebResponse)q.GetResponse()) {
                    r.Answer = Spent;
                    r.Http = (int)a.StatusCode;
                    r.Redirect = r.Http >= 300 && r.Http < 400 && !String.IsNullOrEmpty(a.Headers["Location"]);
                    if (bytes == 0) return;
                    if (r.Http != 200) throw Stop("http");
                    if (a.ContentLength >= 0 && a.ContentLength != bytes || !String.IsNullOrEmpty(a.ContentEncoding)) throw Stop("payload");
                    late.CancelAfter((int)Math.Max(1, Math.Min(limits.Transfer, limits.Total - Now)));
                    var buffer = new byte[65536];
                    using (var s = a.GetResponseStream()) Count(0, bytes, r, total => s.Read(buffer, 0, buffer.Length));
                }
            } catch (WebException e) {
                var a = e.Response as HttpWebResponse;
                if (a == null) throw;
                r.Http = (int)a.StatusCode;
                a.Close();
                // The proxy or the server declined. Both look the same from here, except a request to sign in.
                throw Stop(r.Http == 407 ? "login" : "http");
            }
        }
    }

    // Our own reason first, then the certificate, then what Windows reported.
    string Explain(Exception e) {
        if (fault != null) return fault;
        if (token.IsCancellationRequested) return "cancel";
        if (verdict != null) return verdict;
        for (var x = e; x != null; x = x.InnerException) {
            var web = x as WebException;
            if (web != null) switch (web.Status) {
                case WebExceptionStatus.Timeout: case WebExceptionStatus.RequestCanceled: return "timeout";
                case WebExceptionStatus.TrustFailure: case WebExceptionStatus.SecureChannelFailure: return "tls";
                case WebExceptionStatus.ServerProtocolViolation: case WebExceptionStatus.MessageLengthLimitExceeded: return "answer";
                case WebExceptionStatus.NameResolutionFailure: case WebExceptionStatus.ProxyNameResolutionFailure:
                case WebExceptionStatus.ConnectFailure: case WebExceptionStatus.RequestProhibitedByProxy: return "proxy";
                default: return "closed";
            }
            var net = x as SocketException;
            if (net != null) return Code(net.SocketErrorCode);
        }
        if (serverClosed) return "closed";
        return stage == "tls" ? "tls" : e is IOException ? "closed" : "failed";
    }
    static string Code(SocketError code) {
        switch (code) {
            case SocketError.HostNotFound: case SocketError.NoData: return "name";
            case SocketError.TryAgain: case SocketError.NoRecovery: return "dns";
            case SocketError.NetworkUnreachable: case SocketError.HostUnreachable: case SocketError.NetworkDown:
            case SocketError.HostDown: case SocketError.AddressNotAvailable: case SocketError.AddressFamilyNotSupported: return "unreachable";
            case SocketError.ConnectionRefused: return "refused";
            case SocketError.AccessDenied: return "denied";
            case SocketError.TimedOut: return "timeout";
            case SocketError.ConnectionReset: case SocketError.ConnectionAborted: case SocketError.NetworkReset:
            case SocketError.Shutdown: case SocketError.NotConnected: return "closed";
            default: return "failed";
        }
    }

    /// The socket as SslStream sees it, with the limits of the current stage and of the whole test.
    sealed class Wire : Stream {
        readonly NetProbe probe;
        readonly Socket socket;
        readonly byte[] store = new byte[65536];
        int at, have;
        public Wire(NetProbe probe, Socket socket) { this.probe = probe; this.socket = socket; }
        public override int Read(byte[] buffer, int offset, int count) {
            if (count == 0) return 0;
            if (at == have) {
                at = have = 0;
                probe.Ready(socket, false);
                have = socket.Receive(store, 0, store.Length, SocketFlags.None);
                if (have == 0) { probe.serverClosed = true; return 0; }
                if ((probe.received += have) > probe.allowed) throw probe.Stop("answer");
            }
            int n = Math.Min(count, have - at);
            Buffer.BlockCopy(store, at, buffer, offset, n);
            at += n;
            return n;
        }
        public override void Write(byte[] buffer, int offset, int count) {
            while (count > 0) {
                probe.Ready(socket, true);
                int n = socket.Send(buffer, offset, count, SocketFlags.None);
                offset += n;
                count -= n;
            }
        }
        protected override void Dispose(bool disposing) { if (disposing) socket.Close(); base.Dispose(disposing); }
        public override void Flush() { }
        public override bool CanRead { get { return true; } }
        public override bool CanWrite { get { return true; } }
        public override bool CanSeek { get { return false; } }
        public override long Length { get { throw new NotSupportedException(); } }
        public override long Position { get { throw new NotSupportedException(); } set { throw new NotSupportedException(); } }
        public override long Seek(long offset, SeekOrigin origin) { throw new NotSupportedException(); }
        public override void SetLength(long value) { throw new NotSupportedException(); }
    }

    /// Counts the content between the size lines of a chunked answer.
    sealed class Chunks {
        int left;
        char state = 's';    // s size, x rest of the size line, c content, e line end after it, f finished
        bool digits;
        public bool Finished { get { return state == 'f'; } }
        public int Content(byte[] b, int from, int to) {
            int content = 0;
            while (from < to && state != 'f') {
                if (state == 'c') {
                    int n = Math.Min(left, to - from);
                    content += n;
                    from += n;
                    if ((left -= n) == 0) state = 'e';
                    continue;
                }
                char c = (char)b[from++];
                if (state == 'e') {
                    if (c == '\n') state = 's'; else if (c != '\r') return -1;
                } else if (c == '\n') {
                    if (!digits) return -1;
                    digits = false;
                    state = left == 0 ? 'f' : 'c';
                } else if (state == 's' && Uri.IsHexDigit(c)) {
                    if (left > 0xFFFFFF) return -1;
                    left = left * 16 + Uri.FromHex(c);
                    digits = true;
                } else if (c != '\r' && state == 's') {
                    if (c != ';' && c != ' ' && c != '\t') return -1;
                    state = 'x';
                }
            }
            return content;
        }
    }
}

/// The Windows resolver that every program uses, including its cache and the hosts file. Dns.GetHostAddresses cannot
/// be interrupted, this can: https://learn.microsoft.com/windows/win32/api/ws2tcpip/nf-ws2tcpip-getaddrinfoexw
static class Names {
    [DllImport("ws2_32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    static extern int GetAddrInfoExW(string name, IntPtr service, int space, IntPtr provider, IntPtr hints, IntPtr result,
        IntPtr timeout, IntPtr overlapped, IntPtr routine, IntPtr handle);
    [DllImport("ws2_32.dll", ExactSpelling = true)] static extern int GetAddrInfoExOverlappedResult(IntPtr overlapped);
    [DllImport("ws2_32.dll", ExactSpelling = true)] static extern int GetAddrInfoExCancel(IntPtr handle);
    [DllImport("ws2_32.dll", ExactSpelling = true)] static extern void FreeAddrInfoExW(IntPtr list);

    [DllImport("dnsapi.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    static extern int DnsQuery_W(string name, ushort type, uint options, IntPtr extra, out IntPtr records, IntPtr reserved);
    [DllImport("dnsapi.dll", ExactSpelling = true)] static extern void DnsFree(IntPtr data, int type);

    /// The DNS client's own result for the IPv4 address of a name, for example 9003 for a name that does not exist.
    /// https://learn.microsoft.com/windows/win32/api/windns/nf-windns-dnsquery_w
    public static int Status(string name) {
        IntPtr records;
        int code = DnsQuery_W(name, 1, 0, IntPtr.Zero, out records, IntPtr.Zero);
        if (records != IntPtr.Zero) DnsFree(records, 1);
        return code;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct AddrInfoEx {
        public int Flags, Family, Type, Protocol;
        public IntPtr AddressLength, CanonicalName, Address, Blob, BlobLength, Provider, Next;
    }

    /// Returns null if finished reports that the caller no longer waits. The request is canceled then.
    public static IPAddress[] Find(string name, Func<WaitHandle, bool> finished) {
        const int pendingCode = 997;
        if (!Socket.OSSupportsIPv4 && !Socket.OSSupportsIPv6) return new IPAddress[0];    // This also starts Winsock.
        // Windows writes into this block until the event is set: OVERLAPPED, the result list and the cancel handle.
        int list = Marshal.SizeOf(typeof(NativeOverlapped)), handle = list + IntPtr.Size;
        var block = Marshal.AllocHGlobal(handle + IntPtr.Size);
        var done = new ManualResetEvent(false);
        bool pending = false;
        try {
            Marshal.StructureToPtr(new NativeOverlapped { EventHandle = done.SafeWaitHandle.DangerousGetHandle() }, block, false);
            Marshal.WriteIntPtr(block, list, IntPtr.Zero);
            Marshal.WriteIntPtr(block, handle, IntPtr.Zero);
            int code = GetAddrInfoExW(name, IntPtr.Zero, 0, IntPtr.Zero, IntPtr.Zero, IntPtr.Add(block, list), IntPtr.Zero,
                block, IntPtr.Zero, IntPtr.Add(block, handle));
            pending = code == pendingCode;
            if (pending) {
                if (!finished(done) || !done.WaitOne(0)) return null;
                pending = false;
                code = GetAddrInfoExOverlappedResult(block);
            }
            if (code != 0) throw new SocketException(code);
            return Read(Marshal.ReadIntPtr(block, list));
        } finally {
            if (pending) {
                GetAddrInfoExCancel(IntPtr.Add(block, handle));    // Sets the event at once.
                pending = !done.WaitOne(3000);
            }
            if (pending) GC.SuppressFinalize(done.SafeWaitHandle);    // Never free what Windows may still write to.
            else {
                var found = Marshal.ReadIntPtr(block, list);
                if (found != IntPtr.Zero) FreeAddrInfoExW(found);
                Marshal.FreeHGlobal(block);
                done.Close();
            }
        }
    }
    static IPAddress[] Read(IntPtr next) {
        var found = new List<IPAddress>();
        while (next != IntPtr.Zero) {
            var item = (AddrInfoEx)Marshal.PtrToStructure(next, typeof(AddrInfoEx));
            next = item.Next;
            // sockaddr_in keeps the address at byte 4, sockaddr_in6 at byte 8.
            bool six = item.Family == (int)AddressFamily.InterNetworkV6;
            if (!six && item.Family != (int)AddressFamily.InterNetwork) continue;
            var bytes = new byte[six ? 16 : 4];
            Marshal.Copy(IntPtr.Add(item.Address, six ? 8 : 4), bytes, 0, bytes.Length);
            var address = new IPAddress(bytes);
            if (!found.Contains(address)) found.Add(address);
        }
        return found.ToArray();
    }
}
}
