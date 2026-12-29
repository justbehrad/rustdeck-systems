using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Web.Script.Serialization;

namespace RustDeck {
/// Finds and downloads a newer installer from the project's GitHub releases.
/// Nothing here runs unless a person checks for updates or turns on automatic checks.
/// The checksum comes from the same release. It detects a damaged or mixed-up download.
/// It cannot detect a release published by somebody who controls the GitHub account.
public static class Updater {
    public const string Project = "https://github.com/justbehrad/rustdeck-systems";
    public const string Latest = "https://api.github.com/repos/justbehrad/rustdeck-systems/releases/latest";
    const int MaxListing = 1 << 20, MaxChecksums = 1 << 16, MaxSetup = 100 << 20;

    public sealed class Release {
        public Version Version;
        public string Setup, Checksums;
        public long Size;
        public string Page { get { return Project + "/releases/tag/v" + Version; } }
    }
    public sealed class UpdateException : Exception {
        public UpdateException(string code) : base(code) { }
    }

    /// Accepts exactly three numeric parts, which is what tagged builds publish.
    public static Version Parse(string text) {
        if (text == null || !Regex.IsMatch(text, @"\A[0-9]{1,5}\.[0-9]{1,5}\.[0-9]{1,5}\z")) return null;
        return new Version(text);
    }

    /// Returns null when the published release is not newer than the running version.
    public static Release Find(string json, string running) {
        var current = Parse(running);
        if (current == null) throw new UpdateException("version");
        Dictionary<string, object> release;
        try { release = new JavaScriptSerializer { MaxJsonLength = MaxListing }.Deserialize<Dictionary<string, object>>(json); }
        catch (ArgumentException) { throw new UpdateException("listing"); }
        catch (InvalidOperationException) { throw new UpdateException("listing"); }
        object value;
        string tag = release != null && release.TryGetValue("tag_name", out value) ? value as string : null;
        var version = tag != null && tag.StartsWith("v", StringComparison.Ordinal) ? Parse(tag.Substring(1)) : null;
        if (version == null) throw new UpdateException("listing");
        foreach (var flag in new[] { "draft", "prerelease" })
            if (release.TryGetValue(flag, out value) && true.Equals(value)) return null;
        if (version <= current) return null;
        // Addresses are built here. The listing only confirms that both files exist.
        string folder = Project + "/releases/download/v" + version + "/";
        var found = new Release {
            Version = version,
            Setup = folder + "RustDeck-Systems-" + version + "-setup-x64.exe",
            Checksums = folder + "SHA256SUMS.txt"
        };
        bool checksums = false;
        var assets = release.TryGetValue("assets", out value) ? value as System.Collections.IEnumerable : null;
        if (assets != null) foreach (var item in assets) {
            var asset = item as Dictionary<string, object>;
            if (asset == null || !asset.TryGetValue("browser_download_url", out value)) continue;
            string address = value as string;
            if (address == found.Checksums) checksums = true;
            if (address == found.Setup && asset.TryGetValue("size", out value))
                found.Size = Convert.ToInt64(value, CultureInfo.InvariantCulture);
        }
        if (!checksums || found.Size <= 0 || found.Size > MaxSetup) throw new UpdateException("files");
        return found;
    }

    /// Reads the digest of exactly one file from a "digest  name" list.
    public static string Digest(string checksums, string name) {
        string result = null;
        foreach (var line in checksums.Split('\n')) {
            var match = Regex.Match(line.TrimEnd('\r'), @"\A([0-9a-fA-F]{64}) [ *](.+)\z");
            if (!match.Success || match.Groups[2].Value != name) continue;
            if (result != null) throw new UpdateException("checksum");
            result = match.Groups[1].Value.ToLowerInvariant();
        }
        if (result == null) throw new UpdateException("checksum");
        return result;
    }

    public static bool Allowed(Uri address) {
        return address.Scheme == Uri.UriSchemeHttps && address.IsDefaultPort && address.UserInfo == "" &&
            (address.Host == "github.com" || address.Host == "api.github.com" ||
             address.Host.EndsWith(".githubusercontent.com", StringComparison.Ordinal));
    }

    static void Fetch(string url, long limit, Stream target, CancellationToken token) {
        AppContext.SetSwitch("Switch.System.Net.DontEnableSystemDefaultTlsVersions", false);
        AppContext.SetSwitch("Switch.System.Net.DontEnableSchUseStrongCrypto", false);
        var address = new Uri(url);
        // Release files redirect to GitHub's file hosts. Check every step.
        for (int hop = 0; hop < 5; hop++) {
            if (!Allowed(address)) throw new UpdateException("address");
            var request = (HttpWebRequest)WebRequest.Create(address);
            request.UserAgent = "RustDeck-Systems";
            request.UseDefaultCredentials = false;
            request.AllowAutoRedirect = false;
            request.Timeout = request.ReadWriteTimeout = 20000;
            using (token.Register(request.Abort))
            using (var response = (HttpWebResponse)request.GetResponse()) {
                int status = (int)response.StatusCode;
                if (status >= 300 && status < 400 && response.Headers["Location"] != null) {
                    address = new Uri(address, response.Headers["Location"]);
                    continue;
                }
                if (status != 200) throw new UpdateException("http");
                using (var source = response.GetResponseStream()) Copy(source, target, limit, token);
                return;
            }
        }
        throw new UpdateException("address");
    }
    public static void Copy(Stream source, Stream target, long limit, CancellationToken token) {
        var buffer = new byte[65536];
        long total = 0;
        for (int n; (n = source.Read(buffer, 0, buffer.Length)) > 0;) {
            token.ThrowIfCancellationRequested();
            if ((total += n) > limit) throw new UpdateException("size");
            target.Write(buffer, 0, n);
        }
    }
    static string Text(string url, int limit, CancellationToken token) {
        using (var memory = new MemoryStream()) {
            Fetch(url, limit, memory, token);
            return Encoding.UTF8.GetString(memory.ToArray());
        }
    }

    public static Release Check(string running, CancellationToken token) {
        return Find(Text(Latest, MaxListing, token), running);
    }

    /// Verifies size and digest. The caller keeps the stream open while starting the
    /// installer, so the checked file cannot be replaced in between.
    public static FileStream Verified(string path, long size, string digest) {
        var file = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read);
        try {
            if (file.Length != size) throw new UpdateException("size");
            using (var sha = SHA256.Create())
                if (BitConverter.ToString(sha.ComputeHash(file)).Replace("-", "").ToLowerInvariant() != digest)
                    throw new UpdateException("checksum");
            return file;
        } catch { file.Dispose(); throw; }
    }

    public static FileStream Download(Release release, CancellationToken token, out string path) {
        string name = release.Setup.Substring(release.Setup.LastIndexOf('/') + 1);
        string digest = Digest(Text(release.Checksums, MaxChecksums, token), name);
        string folder = Path.Combine(Path.GetTempPath(), "RustDeck-update-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(folder);
        path = Path.Combine(folder, name);
        try {
            using (var target = new FileStream(path, FileMode.CreateNew, FileAccess.Write, FileShare.None))
                Fetch(release.Setup, release.Size, target, token);
            return Verified(path, release.Size, digest);
        } catch { Remove(path); throw; }
    }

    /// Removes only the download and the folder created for it.
    public static void Remove(string path) {
        try {
            if (path == null) return;
            File.Delete(path);
            Directory.Delete(Path.GetDirectoryName(path));
        } catch (IOException) { } catch (UnauthorizedAccessException) { }
    }
}
}
