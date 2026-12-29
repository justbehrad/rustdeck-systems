using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Runtime.InteropServices;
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
        public string Setup, Checksums, SetupDigest, ChecksumsDigest;
        public long Size, ChecksumsSize;
        public string Page { get { return Project + "/releases/tag/v" + Version; } }
    }
    public sealed class UpdateException : Exception {
        public UpdateException(string code) : base(code) { }
    }

    /// Accepts exactly three numeric parts, which is what tagged builds publish.
    public static Version Parse(string text) {
        if (text == null || !Regex.IsMatch(text, @"\A[0-9]{1,5}\.[0-9]{1,5}\.[0-9]{1,5}\z")) return null;
        var parsed = new Version(text);
        return text == parsed.ToString() ? parsed : null;
    }

    static object Field(Dictionary<string,object> obj, string key) {
        object item;
        return obj != null && obj.TryGetValue(key, out item) ? item : null;
    }

    // Both assets must have been uploaded by the project's release workflow.
    // Pin their sizes and hashes at check time, not after the user agrees to install.
    static long ReadAsset(Dictionary<string,object> asset, string url, int max, out string digest) {
        var uploader = Field(asset,"uploader") as Dictionary<string,object>;
        object bytes = Field(asset,"size");
        string hash = Field(asset,"digest") as string;
        if (Field(asset,"state") as string != "uploaded" ||
            Field(asset,"name") as string != url.Substring(url.LastIndexOf('/') + 1) ||
            Field(uploader,"login") as string != "github-actions[bot]" ||
            !(bytes is int) || (int)bytes <= 0 || (int)bytes > max ||
            hash == null || !Regex.IsMatch(hash, @"\Asha256:[a-f0-9]{64}\z"))
            throw new UpdateException("files");
        digest = hash.Substring(7);
        return (int)bytes;
    }

    /// Returns null when the published release is not newer than the running version.
    public static Release Find(string json, string running) {
        var current = Parse(running);
        if (current == null) throw new UpdateException("version");
        Dictionary<string, object> release;
        try { release = new JavaScriptSerializer { MaxJsonLength = MaxListing }.Deserialize<Dictionary<string, object>>(json); }
        catch (ArgumentException) { throw new UpdateException("listing"); }
        catch (InvalidOperationException) { throw new UpdateException("listing"); }
        string tag = Field(release,"tag_name") as string;
        var version = tag != null && tag.StartsWith("v", StringComparison.Ordinal) ? Parse(tag.Substring(1)) : null;
        if (version == null) throw new UpdateException("listing");
        foreach (var flag in new[] { "draft", "prerelease" }) {
            object value = Field(release,flag);
            if (!(value is bool)) throw new UpdateException("listing");
            if ((bool)value) return null;
        }
        if (version <= current) return null;
        // Addresses are built here. The listing only confirms that both files exist.
        string folder = Project + "/releases/download/v" + version + "/";
        var found = new Release {
            Version = version,
            Setup = folder + "RustDeck-Systems-" + version + "-setup-x64.exe",
            Checksums = folder + "SHA256SUMS.txt"
        };
        var assets = Field(release,"assets") as System.Collections.IList;
        if (assets != null) foreach (var item in assets) {
            var asset = item as Dictionary<string, object>;
            string address = Field(asset,"browser_download_url") as string;
            if (address == found.Checksums) {
                if (found.ChecksumsSize != 0) throw new UpdateException("files");
                found.ChecksumsSize = ReadAsset(asset,address,MaxChecksums,out found.ChecksumsDigest);
            }
            if (address == found.Setup) {
                if (found.Size != 0) throw new UpdateException("files");
                found.Size = ReadAsset(asset,address,MaxSetup,out found.SetupDigest);
            }
        }
        if (found.ChecksumsSize == 0 || found.Size == 0) throw new UpdateException("files");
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
        return address != null && address.IsAbsoluteUri && address.Scheme == Uri.UriSchemeHttps &&
            address.IsDefaultPort && address.UserInfo == "" && address.Fragment == "" &&
            (address.Host == "github.com" || address.Host == "api.github.com" ||
             address.Host == "release-assets.githubusercontent.com" || address.Host == "objects.githubusercontent.com");
    }

    static void Fetch(string url, long limit, Stream target, CancellationToken token) {
        AppContext.SetSwitch("Switch.System.Net.DontEnableSystemDefaultTlsVersions", false);
        AppContext.SetSwitch("Switch.System.Net.DontEnableSchUseStrongCrypto", false);
        var address = new Uri(url);
        // Release files redirect to GitHub's file hosts. Check every step.
        for (int hop = 0; hop < 5; hop++) {
            token.ThrowIfCancellationRequested();
            if (!Allowed(address) || (hop > 0 && (url == Latest || address.Host == "api.github.com" || address.Host == "github.com")))
                throw new UpdateException("address");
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
                if (status != 200 || response.ContentLength > limit) throw new UpdateException("http");
                using (var source = response.GetResponseStream()) Copy(source, target, limit, token);
                return;
            }
        }
        throw new UpdateException("address");
    }
    public static void Copy(Stream source, Stream target, long limit, CancellationToken token) {
        token.ThrowIfCancellationRequested();
        var buffer = new byte[65536];
        long total = 0;
        for (int n; (n = source.Read(buffer, 0, buffer.Length)) > 0;) {
            token.ThrowIfCancellationRequested();
            if ((total += n) > limit) throw new UpdateException("size");
            target.Write(buffer, 0, n);
        }
    }
    public static Release Check(string running, CancellationToken token) {
        using (var memory = new MemoryStream()) {
            Fetch(Latest, MaxListing, memory, token);
            return Find(Encoding.UTF8.GetString(memory.ToArray()), running);
        }
    }

    static void Verify(Stream input, long size, string digest) {
        if (input.Length != size) throw new UpdateException("size");
        input.Position = 0;
        using (var sha = SHA256.Create())
            if (BitConverter.ToString(sha.ComputeHash(input)).Replace("-", "").ToLowerInvariant() != digest)
                throw new UpdateException("checksum");
    }

    internal static void VerifyManifest(Release release, MemoryStream memory) {
        Verify(memory,release.ChecksumsSize,release.ChecksumsDigest);
        if (Digest(Encoding.UTF8.GetString(memory.ToArray()),Path.GetFileName(release.Setup)) != release.SetupDigest)
            throw new UpdateException("checksum");
    }

    /// Verifies size and digest. The caller keeps the stream open while starting the
    /// installer, so the checked file cannot be replaced in between.
    public static FileStream Verified(string path, long size, string digest) {
        var file = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read);
        try {
            Verify(file,size,digest);
            return file;
        } catch { file.Dispose(); throw; }
    }

    // Delegate zone marking and local attachment policy to Windows. Keep the
    // IAttachmentExecute methods in shobjidl_core.h order through Save().
    [ComImport, Guid("73db1241-1e85-4581-8e4f-a81e1d0f8c57"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAttachmentExecute {
        void SetClientTitle([MarshalAs(UnmanagedType.LPWStr)] string title);
        void SetClientGuid(ref Guid id);
        void SetLocalPath([MarshalAs(UnmanagedType.LPWStr)] string path);
        void SetFileName([MarshalAs(UnmanagedType.LPWStr)] string name);
        void SetSource([MarshalAs(UnmanagedType.LPWStr)] string source);
        void SetReferrer([MarshalAs(UnmanagedType.LPWStr)] string referrer);
        void CheckPolicy();
        void Prompt(IntPtr parent, int prompt, out int action);
        [PreserveSig] int Save();
    }

    static void SaveAttachment(string path, string url) {
        var type = Type.GetTypeFromCLSID(new Guid("4125dd96-e03a-4103-8f70-e0597d803b9c"),true);
        var policy = (IAttachmentExecute)Activator.CreateInstance(type);
        try {
            policy.SetLocalPath(path);
            policy.SetSource(url);
            if (policy.Save() != 0) throw new UpdateException("policy");
        } finally { Marshal.ReleaseComObject(policy); }
    }

    public static FileStream Download(Release release, CancellationToken token, out string path) {
        string name = release.Setup.Substring(release.Setup.LastIndexOf('/') + 1);
        using (var memory = new MemoryStream()) {
            Fetch(release.Checksums, release.ChecksumsSize, memory, token);
            VerifyManifest(release,memory);
        }
        token.ThrowIfCancellationRequested();
        string folder = Path.Combine(Path.GetTempPath(), "RustDeck-update-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(folder);
        path = Path.Combine(folder, name);
        try {
            using (var target = new FileStream(path, FileMode.CreateNew, FileAccess.ReadWrite, FileShare.None)) {
                Fetch(release.Setup, release.Size, target, token);
                Verify(target,release.Size,release.SetupDigest);
            }
            token.ThrowIfCancellationRequested();
            SaveAttachment(path,release.Setup);
            token.ThrowIfCancellationRequested();
            return Verified(path, release.Size, release.SetupDigest);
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
