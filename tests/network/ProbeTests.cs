// sources: NetProbe.cs
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Security;
using System.Net.Sockets;
using System.Security.Authentication;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using RustDeck;

// Every server here listens on 127.0.0.1 or ::1. No test looks up a public name or contacts another computer.
static class ProbeTests {
    // PUBLIC TEST KEY, not a secret. Made once with openssl, trusted by nothing, password "test".
    // Good is valid from 2020 to 2120 for "localhost" and "proxied.test". Old was valid for "localhost" in 2001.
    static readonly X509Certificate2 Good = new X509Certificate2(Convert.FromBase64String(
        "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"), "test");
    static readonly X509Certificate2 Old = new X509Certificate2(Convert.FromBase64String(
        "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"), "test");
    static readonly bool Windows = Environment.OSVersion.Platform == PlatformID.Win32NT;
    static int failed, passed;
    static void Check(bool ok, string name) {
        if (ok) { passed++; return; }
        failed++;
        Console.WriteLine("FAIL " + name);
    }
    static void Is(ProbeResult r, string error, string stage, string name) {
        Check(r.Error == error && r.Stage == stage, name + ": " + (r.Error ?? "ok") + " at " + (r.Stage ?? "-") + ", " + (int)r.Total + " ms");
    }

    /// One local server. Each connection has a thread, which afterwards waits for the client to close.
    sealed class Server : IDisposable {
        readonly TcpListener listener;
        readonly Action<Socket> serve;
        readonly Stopwatch clock = Stopwatch.StartNew();
        int open;
        public readonly int Port;
        public readonly List<double> Accepted = new List<double>();
        public long Unread;
        public Server(IPAddress address, Action<Socket> serve, int port = 0) {
            this.serve = serve;
            listener = new TcpListener(address, port);
            listener.Start();
            Port = ((IPEndPoint)listener.LocalEndpoint).Port;
            Start(Accept);
        }
        static void Start(ThreadStart work) { new Thread(work) { IsBackground = true }.Start(); }
        void Accept() {
            for (;;) {
                Socket s;
                try { s = listener.AcceptSocket(); } catch (Exception) { return; }
                Interlocked.Increment(ref open);
                lock (Accepted) Accepted.Add(clock.Elapsed.TotalMilliseconds);
                Start(delegate { Serve(s); });
            }
        }
        void Serve(Socket s) {
            try {
                s.NoDelay = true;
                s.ReceiveTimeout = s.SendTimeout = 9000;
                serve(s);
                var rest = new byte[4096];
                for (int n; (n = s.Receive(rest)) > 0;) Interlocked.Add(ref Unread, n);
            } catch (Exception) { } finally { s.Close(); Interlocked.Decrement(ref open); }
        }
        public int Count { get { lock (Accepted) return Accepted.Count; } }
        /// True once the client has made this many connections and closed all of them.
        public bool Released(int connections = 1) {
            for (int i = 0; i < 100 && (Count < connections || open > 0); i++) Thread.Sleep(20);
            return open == 0;
        }
        public void Dispose() { listener.Stop(); }
    }

    static string ReadHeader(Stream s) {
        var text = new StringBuilder();
        var one = new byte[1];
        while (!text.ToString().EndsWith("\r\n\r\n") && s.Read(one, 0, 1) == 1) text.Append((char)one[0]);
        return text.ToString();
    }
    static void Send(Stream s, string text) { Send(s, Encoding.ASCII.GetBytes(text)); }
    static void Send(Stream s, byte[] bytes) { s.Write(bytes, 0, bytes.Length); s.Flush(); }
    static void Tls(Socket s, X509Certificate2 certificate, Action<SslStream, string> answer) {
        var tls = new SslStream(new NetworkStream(s, true), false);
        tls.AuthenticateAsServer(certificate, false, (SslProtocols)(Windows ? 0 : 3072), false);
        answer(tls, ReadHeader(tls));
    }
    static Server Web(Action<SslStream, string> answer) { return new Server(IPAddress.Loopback, s => Tls(s, Good, answer)); }
    static Server Web(string answer) { return Web((s, request) => Send(s, answer)); }

    sealed class Fixed : IWebProxy {
        public Uri Address;
        public int Delay;
        public ICredentials Credentials { get; set; }
        public Uri GetProxy(Uri destination) { return Address ?? destination; }
        public bool IsBypassed(Uri host) { Thread.Sleep(Delay); return Address == null; }
    }
    static NetProbe Probe(int port, ProbeLimits limits = null, CancellationToken token = default(CancellationToken), string host = "localhost") {
        return new NetProbe(host, port, limits ?? new ProbeLimits(), token) {
            Proxy = new Fixed(),
            Resolver = (name, finished) => new[] { IPAddress.Loopback },
            TestIssuer = c => c.GetCertHashString() == Good.GetCertHashString() || c.GetCertHashString() == Old.GetCertHashString()
        };
    }
    // The destination has a name that only the proxy may see. Looking it up here fails the test.
    static NetProbe Behind(Server proxy, ProbeLimits limits = null, CancellationToken token = default(CancellationToken)) {
        var probe = Probe(1, limits, token, "proxied.test");
        probe.Resolver = (name, finished) => { throw new InvalidOperationException("looked up " + name); };
        probe.Proxy = new Fixed { Address = new Uri("http://127.0.0.1:" + proxy.Port) };
        return probe;
    }
    static ProbeLimits Short(int ms) {
        return new ProbeLimits { Search = ms, Lookup = ms, Connect = ms, Handshake = ms, Answer = ms, Transfer = ms, Total = 9000 };
    }

    static void Statistics() {
        var samples = new double[] { 12, 10, 11, 40, 10, 10, 13, 11, -1, 12 };
        Check(ProbeStats.Median(samples) == 11 && ProbeStats.Rank(samples, 0) == 10, "median and minimum of the answered samples");
        Check(ProbeStats.Rank(samples, 95) == 40, "below 20 samples the 95th percentile is the maximum");
        Check(ProbeStats.Variation(samples) == 2, "variation skips a lost neighbour");
        var many = Enumerable.Range(1, 20).Select(n => (double)n).ToArray();
        Check(ProbeStats.Rank(many, 95) == 19 && ProbeStats.Rank(many.Take(19), 95) == 19 && ProbeStats.Rank(many, 100) == 20, "nearest rank");
        Check(ProbeStats.Median(new double[] { 4, 1, 3, 2 }) == 2.5 && ProbeStats.Median(new double[] { 7 }) == 7, "even and single median");
        Check(ProbeStats.Median(new double[] { -1 }) == -1 && ProbeStats.Rank(new double[0], 95) == -1 && ProbeStats.Variation(new double[] { 5 }) == -1, "nothing to measure");
    }

    static void Secure() {
        string request = null;
        using (var server = Web((s, text) => { request = text; Send(s, "HTTP/1.1 302 Found\r\nLocation: https://elsewhere.invalid/\r\n\r\n"); })) {
            var r = Probe(server.Port).Https("/");
            Is(r, null, null, "redirect");
            Check(r.Http == 302 && r.Redirect && server.Count == 1, "a redirect is reported and not followed");
            Check(request == "HEAD / HTTP/1.1\r\nHost: localhost:" + server.Port + "\r\nConnection: close\r\n\r\n", "the request names nothing else: " + request);
            Check(r.Lookup >= 0 && r.Connect >= 0 && r.Handshake > 0 && r.Answer > 0 && r.Transfer == -1 && r.Family == "IPv4" && r.IPv4 == 1, "every stage is timed");
            Check(r.Lookup + r.Connect + r.Handshake + r.Answer <= r.Total + .01 && r.Milliseconds == r.Total, "stages fit into the total");
            Check(r.Tls == "TLS 1.2" || Windows && r.Tls == "TLS 1.3", "negotiated version " + r.Tls);
            Check(server.Released(), "the socket is closed after success");
            if (Windows) Console.WriteLine("negotiated " + r.Tls);
        }
        using (var server = Web("HTTP/1.1 103 Early Hints\r\nLink: </x>\r\n\r\nHTTP/1.1 503 Busy\r\nno colon here\r\n\r\n")) {
            var r = Probe(server.Port).Https("/");
            Is(r, null, null, "an error page also proves the connection");
            Check(r.Http == 503 && !r.Redirect, "interim answers and odd lines are skipped");
        }
        foreach (var bad in new[] { "SSH-2.0-test\r\n\r\n", "HTTP/1.1 999 Odd\r\n\r\n", "HTTP/2 200\r\n\r\n", "HTTP/1.1 20 OK\r\n\r\n",
                                    "HTTP/1.1 200 OK\r\nX: " + new string('a', 40000) + "\r\n\r\n" })
            using (var server = Web(bad)) {
                Is(Probe(server.Port).Https("/"), "answer", "answer", "unexpected answer " + bad.Substring(0, 12).Trim());
                Check(server.Released(), "closed after an unexpected answer");
            }
        if (!Socket.OSSupportsIPv6) Console.WriteLine("skipped the ::1 server, this computer has no IPv6");
        else using (var server = new Server(IPAddress.IPv6Loopback, s => Tls(s, Good, (t, q) => Send(t, "HTTP/1.1 200 OK\r\n\r\n")))) {
            var probe = Probe(server.Port);
            probe.Resolver = (name, finished) => new[] { IPAddress.IPv6Loopback, IPAddress.Loopback };
            var r = probe.Https("/");
            Is(r, null, null, "IPv6");
            Check(r.Family == "IPv6" && r.Missed == 0 && r.IPv6 == 1 && r.IPv4 == 1, "family of the used address");
        }
        using (var server = Web("HTTP/1.1 200 OK\r\n\r\n")) {
            var probe = Probe(server.Port);
            probe.Resolver = (name, finished) => new[] { IPAddress.IPv6Loopback, IPAddress.Loopback };
            var r = probe.Https("/");
            Is(r, null, null, "second address");
            Check(r.Family == "IPv4" && r.Missed == 1 && r.MissedFamily == "IPv6", "a family without an answer is reported");
        }
    }

    static void Failures() {
        var spare = new TcpListener(IPAddress.Loopback, 0);
        spare.Start();
        int free = ((IPEndPoint)spare.LocalEndpoint).Port;
        spare.Stop();
        Is(Probe(free).Https("/"), "refused", "connect", "closed port");
        foreach (int code in new[] { 11001, 11004, 11002, 10013 }) {
            var probe = Probe(free);
            probe.Resolver = (name, finished) => { throw new SocketException(code); };
            Is(probe.Lookup(), code == 11002 ? "dns" : code == 10013 ? "denied" : "name", "lookup", "Windows error " + code);
        }
        var none = Probe(free);
        none.Resolver = (name, finished) => new[] { IPAddress.Broadcast };    // Never leaves the computer.
        Is(none.Https("/"), "unreachable", "connect", "no route");
        none = Probe(free);
        none.Resolver = (name, finished) => new IPAddress[0];
        Is(none.Https("/"), "name", "lookup", "no address");

        using (var server = new Server(IPAddress.Loopback, s => { })) {
            var r = Probe(server.Port, Short(400)).Https("/");
            Is(r, "timeout", "tls", "silent server");
            Check(r.Total < 1500 && r.Connect >= 0 && r.Handshake == -1 && server.Released(), "silence ends in time and closes the socket");
        }
        using (var server = new Server(IPAddress.Loopback, s => s.Close())) Is(Probe(server.Port).Https("/"), "closed", "tls", "closed during TLS");
        using (var server = new Server(IPAddress.Loopback, s => Send(new NetworkStream(s), "HTTP/1.1 400 Bad Request\r\n\r\n" + new string(' ', 600))))
            Is(Probe(server.Port).Https("/"), "tls", "tls", "no TLS on this port");
        using (var server = Web((s, q) => s.Close())) Is(Probe(server.Port).Https("/"), "closed", "answer", "closed without an answer");
        using (var server = Web("HTTP/1.1 200 OK\r\nServer: x")) {
            var r = Probe(server.Port, Short(400)).Https("/");
            Is(r, "timeout", "answer", "unfinished header");
            Check(r.Answer >= 0, "the first byte was seen");
        }
        using (var server = Web((s, q) => { for (;;) { Send(s, "H"); Thread.Sleep(60); } })) {
            var r = Probe(server.Port, Short(500)).Https("/");
            Check(r.Error == "answer" || r.Error == "timeout", "slow nonsense " + r.Error);
        }
        using (var server = Web((s, q) => { foreach (char c in "HTTP/1.1 200 OK\r\nX: " + new string('y', 500)) { Send(s, c.ToString()); Thread.Sleep(30); } })) {
            var r = Probe(server.Port, Short(500)).Https("/");
            Is(r, "timeout", "answer", "slow drip");
            Check(r.Total < 2500 && server.Released(), "a drip cannot stretch the limit");
        }

        using (var server = Web("HTTP/1.1 200 OK\r\n\r\n")) {
            var probe = Probe(server.Port);
            probe.TestIssuer = null;
            Is(probe.Https("/"), "untrusted", "tls", "unknown issuer");
            // Mono reports a wrong name only as an unknown issuer.
            if (Windows) Is(Probe(server.Port, null, default(CancellationToken), "other.test").Https("/"), "mismatch", "tls", "certificate for another name");
            Check(server.Released(), "closed after a bad certificate");
        }
        using (var server = new Server(IPAddress.Loopback, s => Tls(s, Old, (t, q) => Send(t, "HTTP/1.1 200 OK\r\n\r\n"))))
            Is(Probe(server.Port).Https("/"), "expired", "tls", "old certificate");
    }

    static void Downloads() {
        const int size = 300000;
        var body = new byte[size];
        Action<Stream, int> content = (s, n) => { for (int at = 0; at < n; at += 30000) s.Write(body, 0, Math.Min(30000, n - at)); s.Flush(); };
        Func<Action<SslStream>, ProbeResult> run = answer => {
            using (var server = Web((s, q) => { answer(s); s.Close(); })) {
                var r = Probe(server.Port).Download("/file", size);
                Check(server.Released() && server.Count == 1, "download closes its socket");
                return r;
            }
        };
        Action<Stream, int> chunk = (s, n) => { Send(s, n.ToString("x") + ";a=b\r\n"); content(s, n); Send(s, "\r\n"); };
        var good = new Dictionary<string, Action<SslStream>> {
            { "length", s => { Send(s, "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\n\r\n"); content(s, size); } },
            { "chunks", s => { Send(s, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"); chunk(s, 1); chunk(s, 70000); chunk(s, 229999); Send(s, "0\r\n\r\n"); } },
            { "until close", s => { Send(s, "HTTP/1.1 200 OK\r\n\r\n"); content(s, size); } }
        };
        foreach (var x in good) {
            var r = run(x.Value);
            Is(r, null, null, "download by " + x.Key);
            Check(r.Count > 0 && r.Count <= size && r.Transfer > 0 && r.Milliseconds == r.Transfer && r.Answer > 0, "transfer is timed apart by " + x.Key);
        }
        var bad = new Dictionary<string, Action<SslStream>> {
            { "truncated", s => { Send(s, "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\n\r\n"); content(s, 90000); } },
            { "other length", s => { Send(s, "HTTP/1.1 200 OK\r\nContent-Length: 300001\r\n\r\n"); content(s, size + 1); } },
            { "too much", s => { Send(s, "HTTP/1.1 200 OK\r\n\r\n"); content(s, size + 1); } },
            { "surplus after the length", s => { Send(s, "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\n\r\n"); s.Write(new byte[size + 1], 0, size + 1); } },
            { "too many chunks", s => { Send(s, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"); chunk(s, size); chunk(s, 5); Send(s, "0\r\n\r\n"); } },
            { "no last chunk", s => { Send(s, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"); chunk(s, size); } },
            { "broken chunk", s => { Send(s, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"); Send(s, "zz\r\n"); } },
            { "compressed", s => { Send(s, "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 300000\r\n\r\n"); content(s, size); } }
        };
        foreach (var x in bad) {
            var r = run(x.Value);
            Check(r.Error == "payload", "download " + x.Key + ": " + r.Error);
            if (x.Key == "truncated") Check(r.Count == 90000 && r.Stage == "transfer", "received part is known: " + r.Count);
        }
        Is(run(s => Send(s, "HTTP/1.1 429 Slow down\r\nContent-Length: 0\r\n\r\n")), "http", "answer", "declined download");
        using (var server = Web((s, q) => { Send(s, "HTTP/1.1 200 OK\r\n\r\n"); for (;;) { content(s, 1000); Thread.Sleep(20); } })) {
            var r = Probe(server.Port, Short(700)).Download("/file", size);
            Is(r, "timeout", "transfer", "slow download");
            Check(r.Count > 0 && r.Count < size && r.Total < 2500 && server.Released(), "slow download stops in time");
        }
    }

    static void Repeated() {
        using (var server = new Server(IPAddress.Loopback, s => { })) {
            var seen = new List<int>();
            var probe = Probe(server.Port);
            probe.Progress = (stage, n) => { if (stage == "connect") seen.Add(n); };
            var r = probe.Latency(10, 60);
            Is(r, null, null, "ten connections");
            Check(r.Samples.Count == 10 && r.Count == 10 && r.Samples.All(n => n >= 0) && r.Family == "IPv4", "ten samples");
            Check(server.Released(10) && server.Count == 10 && server.Unread == 0, "nothing was sent and nothing stays open");
            Check(r.Total >= 9 * 60 && server.Accepted.Last() - server.Accepted[0] > 9 * 60 - 40, "connections keep their distance");
            Check(seen.SequenceEqual(Enumerable.Range(0, 11)), "progress counts");
            Check(r.Milliseconds == ProbeStats.Median(r.Samples), "median");
        }
        Server three = null;
        using (three = new Server(IPAddress.Loopback, s => { if (three.Count == 3) three.Dispose(); })) {
            var r = Probe(three.Port, Short(300)).Latency(5, 100);
            Is(r, null, null, "server that goes away");
            Check(r.Count == 3 && r.Samples.Count == 5 && r.Samples[4] == -1, "lost connections are counted: " + r.Count);
        }
        using (var server = new Server(IPAddress.Loopback, s => { })) {
            var probe = Probe(server.Port, Short(1000));
            probe.Resolver = (name, finished) => new[] { IPAddress.IPv6Loopback, IPAddress.Loopback };
            var r = probe.Latency(4, 20);
            Check(r.Error == null && r.Samples.Count == 4 && r.Count == 3 && r.Missed == 1 && r.MissedFamily == "IPv6", "moves on to the next address");
        }
        using (var stuck = new Stuck()) {
            var r = Probe(stuck.Port, new ProbeLimits { Connect = 200, Total = 900 }).Latency(10, 200);
            Check(r.Error == "timeout" && r.Stage == "connect" && r.Total < 1500 && r.Samples.Count < 10, "all limits together end the test: " + r.Error + " " + r.Samples.Count);
        }
        var refused = Probe(1);
        refused.Proxy = new Fixed { Address = new Uri("http://127.0.0.1:9/") };
        Is(refused.Latency(10, 200), "proxied", "search", "a proxy is not bypassed");
    }

    /// A port where a connection stays undecided. Linux drops it when the queue is full. Windows repeats it for about two seconds.
    sealed class Stuck : IDisposable {
        readonly List<Socket> all = new List<Socket>();
        public readonly int Port;
        public Stuck() {
            var s = new Socket(AddressFamily.InterNetwork, SocketType.Stream, ProtocolType.Tcp);
            s.Bind(new IPEndPoint(IPAddress.Loopback, 0));
            all.Add(s);
            Port = ((IPEndPoint)s.LocalEndPoint).Port;
            if (Windows) return;
            s.Listen(1);
            for (int i = 0; i < 4; i++) {
                var c = new Socket(AddressFamily.InterNetwork, SocketType.Stream, ProtocolType.Tcp) { Blocking = false };
                try { c.Connect(new IPEndPoint(IPAddress.Loopback, Port)); } catch (SocketException) { }
                all.Add(c);
            }
            Thread.Sleep(50);
        }
        public void Dispose() { foreach (var s in all) s.Close(); }
    }

    // Cancels shortly after the named stage began and expects an answer without delay.
    static void Cancel(string stage, string name, Func<CancellationToken, NetProbe> make, Func<NetProbe, ProbeResult> run) {
        using (var source = new CancellationTokenSource()) {
            var since = new Stopwatch();
            var probe = make(source.Token);
            probe.Progress = (at, n) => {
                if (at != stage || since.IsRunning) return;
                since.Start();
                Task.Delay(120).ContinueWith(t => source.Cancel());
            };
            var r = run(probe);
            double took = since.Elapsed.TotalMilliseconds;
            Is(r, "cancel", stage, "cancel " + name);
            Check(took > 100 && took < 700, "cancel " + name + " took " + (int)took + " ms");
        }
    }
    static void Cancellation() {
        using (var source = new CancellationTokenSource())
        using (var server = new Server(IPAddress.Loopback, s => { })) {
            source.Cancel();
            Is(Probe(server.Port, null, source.Token).Https("/"), "cancel", "search", "canceled before it starts");
            Thread.Sleep(100);
            Check(server.Count == 0, "no connection after a cancel");
        }
        Cancel("search", "proxy search", t => { var p = Probe(1, null, t); p.Proxy = new Fixed { Delay = 1500 }; return p; }, p => p.Https("/"));
        Cancel("lookup", "lookup", t => {
            var p = Probe(1, null, t);
            p.Resolver = (host, finished) => finished(new ManualResetEvent(false)) ? new IPAddress[0] : null;
            return p;
        }, p => p.Lookup());
        using (var stuck = new Stuck()) Cancel("connect", "connect", t => Probe(stuck.Port, null, t), p => p.Https("/"));
        using (var server = new Server(IPAddress.Loopback, s => { })) {
            Cancel("tls", "TLS", t => Probe(server.Port, null, t), p => p.Https("/"));
            Cancel("connect", "pause between connections", t => Probe(server.Port, null, t), p => p.Latency(10, 1000));
            Check(server.Released(), "a canceled test closes its socket");
        }
        using (var server = Web((s, q) => { if (q.StartsWith("GET")) Send(s, "HTTP/1.1 200 OK\r\n\r\nx"); Thread.Sleep(3000); })) {
            Cancel("answer", "answer", t => Probe(server.Port, null, t), p => p.Https("/"));
            Cancel("transfer", "transfer", t => Probe(server.Port, null, t), p => p.Download("/", 1000));
        }
        using (var server = new Server(IPAddress.Loopback, s => { }))
            Cancel("tunnel", "proxy", t => Behind(server, null, t), p => p.Https("/"));
    }

    static void Proxies() {
        string connect = null, request = null;
        string answer = "HTTP/1.1 301 Moved\r\nLocation: https://elsewhere.invalid/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        using (var server = new Server(IPAddress.Loopback, s => {
            var plain = new NetworkStream(s);
            connect = ReadHeader(plain);
            Send(plain, "HTTP/1.1 200 Connected\r\n\r\n");
            Tls(s, Good, (t, q) => { request = q; Send(t, answer); if (q.StartsWith("GET")) Send(t, new byte[300000]); t.Close(); s.Close(); });
        })) {
            Func<NetProbe> make = () => Behind(server);
            var r = make().Https("/");
            Is(r, null, null, "HTTPS through a proxy");
            Check(r.Proxied && r.Http == 301 && r.Redirect && r.Tls != null && r.Connect >= 0 && r.Tunnel > 0 && r.Handshake > 0 && r.Answer > 0, "every step through the proxy is timed");
            Check(connect == "CONNECT proxied.test:1 HTTP/1.1\r\nHost: proxied.test:1\r\n\r\n" && server.Released() && server.Count == 1, "the proxy gets the name and nothing else: " + connect);
            Check(request == "HEAD / HTTP/1.1\r\nHost: proxied.test:1\r\nConnection: close\r\n\r\n", "the request inside the tunnel: " + request);
            answer = "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\nConnection: close\r\n\r\n";
            r = make().Download("/file", 300000);
            Is(r, null, null, "download through a proxy");
            Check(r.Count > 290000 && r.Transfer > 0 && r.Answer > 0, "transfer is timed behind a proxy: " + r.Count);
            answer = "HTTP/1.1 200 OK\r\nContent-Length: 300001\r\nConnection: close\r\n\r\n";
            Check(make().Download("/file", 300000).Error == "payload", "wrong size behind a proxy");
        }
        using (var server = new Server(IPAddress.Loopback, s => {
            var plain = new NetworkStream(s);
            ReadHeader(plain);
            Send(plain, "HTTP/1.1 407 Sign in\r\nProxy-Authenticate: Basic realm=\"x\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            s.Close();
        })) {
            Is(Behind(server).Https("/"), "login", "tunnel", "a proxy that asks to sign in");
            Check(server.Released(), "closed after a proxy that asks to sign in");
        }
        using (var server = new Server(IPAddress.Loopback, s => { })) {
            var r = Behind(server, new ProbeLimits { Tunnel = 600 }).Https("/");
            Is(r, "timeout", "tunnel", "silent proxy");
            Check(r.Total < 1800 && server.Released(), "a silent proxy ends in time and closes the socket");
            server.Dispose();
            Is(Behind(server).Https("/"), "proxy", "connect", "a proxy that is not there");
        }
        using (var server = new Server(IPAddress.Loopback, s => { var plain = new NetworkStream(s); ReadHeader(plain); Send(plain, "HTTP/1.1 502 Bad Gateway\r\n\r\n"); })) {
            var r = Behind(server).Download("/file", 1000);
            Is(r, "proxy", "tunnel", "a proxy that declines");
            Check(r.Http == 502, "its reason is known");
        }
        var slow = Probe(1, Short(300));
        slow.Proxy = new Fixed { Delay = 1200 };
        Is(slow.Https("/"), "timeout", "search", "endless proxy search");
    }

    // The real Windows resolver. It answers "localhost" itself without asking any server.
    static void WindowsNames() {
        var found = Names.Find("localhost", done => done.WaitOne(5000));
        Check(found != null && found.Length > 0 && found.All(IPAddress.IsLoopback), "localhost through Windows");
        for (int i = 0; i < 300; i++) Names.Find("localhost", done => false);
        for (int i = 0; i < 20; i++) try { Names.Find("localhost", done => { throw new InvalidOperationException(); }); } catch (InvalidOperationException) { }
        GC.Collect();
        Check(Names.Find("localhost", done => done.WaitOne(5000)).SequenceEqual(found), "abandoned lookups do no harm");
        var r = new NetProbe("localhost", 443, new ProbeLimits(), CancellationToken.None).Lookup();
        Check(r.Error == null && r.Count == found.Length && r.Count == r.IPv4 + r.IPv6 && r.Milliseconds == r.Lookup, "lookup test");
    }

    static int Main() {
        var clock = Stopwatch.StartNew();
        foreach (var part in new Action[] { Statistics, Secure, Failures, Downloads, Repeated, Cancellation, Proxies, WindowsNames }) {
            if (part == WindowsNames && !Windows) { Console.WriteLine("skipped WindowsNames, it needs Windows"); continue; }
            try { part(); } catch (Exception e) { Check(false, part.Method.Name + " stopped: " + e); }
            Console.WriteLine(part.Method.Name + " " + clock.ElapsedMilliseconds + " ms");
        }
        Console.WriteLine(passed + " checks passed, " + failed + " failed");
        return failed == 0 ? 0 : 1;
    }
}
