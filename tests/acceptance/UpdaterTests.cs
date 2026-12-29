using System;
using System.IO;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using System.Web.Script.Serialization;
using RustDeck;

// Offline only. Never fetch, launch, or install anything.
static class UpdaterTests {
    const string Name = "RustDeck-Systems-1.0.1-setup-x64.exe";
    static string Hash(byte[] bytes) {
        using (var sha = SHA256.Create())
            return BitConverter.ToString(sha.ComputeHash(bytes)).Replace("-", "").ToLowerInvariant();
    }
    static void Check(bool success, string label) {
        if (!success) throw new Exception(label);
    }
    static void Reject(Action action, string reason) {
        try { action(); } catch (Updater.UpdateException e) {
            if (e.Message == reason) return;
            throw;
        }
        throw new Exception("Expected rejection for " + reason);
    }
    static object Asset(string name, byte[] bytes) {
        return new {
            name, size = bytes.Length, state = "uploaded", digest = "sha256:" + Hash(bytes),
            browser_download_url = Updater.Project + "/releases/download/v1.0.1/" + name,
            uploader = new {login = "github-actions[bot]"}
        };
    }
    public static void Main() {
        var setup = Encoding.ASCII.GetBytes("disposable test data");
        string digest = Hash(setup);
        string line = digest + "  " + Name + "\r\n";
        var checksums = Encoding.ASCII.GetBytes(line);
        var serializer = new JavaScriptSerializer();
        var exe = Asset(Name,setup);
        var sums = Asset("SHA256SUMS.txt",checksums);
        Func<object[],string> listing = assets => serializer.Serialize(
            new { tag_name = "v1.0.1", prerelease = false, draft = false, assets });
        string json = listing(new[] { exe,sums });
        var found = Updater.Find(json,"1.0.0");
        Check(found != null && found.SetupDigest == digest && found.Size == setup.Length,"Valid update missing");
        Check(Updater.Find(json,"1.0.1") == null && Updater.Find(json,"1.0.2") == null,"Version regression");
        Check(Updater.Find(json.Replace("false","true"),"1.0.0") == null,"Unreleased version");
        Reject(()=>Updater.Find(json.Replace("false","null"),"1.0.0"),"listing");
        Reject(()=>Updater.Find(json.Replace("v1.0.1","v01.0.1"),"1.0.0"),"listing");
        Reject(()=>Updater.Find(listing(new[] { exe,sums,exe }),"1.0.0"),"files");
        foreach (var bad in new[] {
            listing(new[] { exe }), listing(new[] { sums }),
            json.Replace("github-actions[bot]","somebody"),
            json.Replace("uploaded","starter"),
            json.Replace("sha256:","md5:"),
            json.Replace("github.com","github.com.invalid"),
            json.Replace("\"size\":20","\"size\":0"),
            json.Replace("\"size\":20","\"size\":1000000000"),
            json.Replace("\"size\":20","\"size\":20.1")
        }) Reject(()=>Updater.Find(bad,"1.0.0"),"files");
        using (var ms = new MemoryStream(checksums)) Updater.VerifyManifest(found,ms);
        var badList = Encoding.ASCII.GetBytes(line.Replace(digest,new string('0',64)));
        using (var ms = new MemoryStream(badList)) {
            Reject(()=>Updater.VerifyManifest(found,ms),"checksum");
            var inconsistent = Updater.Find(listing(new[] {exe,Asset("SHA256SUMS.txt",badList)}),"1.0.0");
            Reject(()=>Updater.VerifyManifest(inconsistent,ms),"checksum");
        }
        Reject(()=>Updater.Digest(line + line,Name),"checksum");
        Reject(()=>Updater.Digest(line,"other.exe"),"checksum");
        foreach (var bad in new[] {"http://github.com/x","https://github.com.invalid","https://user@github.com/x",
                                   "https://github.com:5555/x","https://raw.githubusercontent.com/x"})
            Check(!Updater.Allowed(new Uri(bad)),"Unexpected download host " + bad);
        Check(Updater.Allowed(new Uri("https://release-assets.githubusercontent.com/file?test=1")),"GitHub asset host");
        using (var ms = new MemoryStream(setup)) {
            Reject(()=>Updater.Copy(ms,Stream.Null,1,CancellationToken.None),"size");
            try { Updater.Copy(ms,Stream.Null,20,new CancellationToken(true)); throw new Exception("Cancellation ignored"); }
            catch (OperationCanceledException) {}
        }
        string temp = Path.GetTempFileName();
        try {
            File.WriteAllBytes(temp,setup);
            Reject(()=>Updater.Verified(temp,setup.Length+1,digest),"size");
            Reject(()=>Updater.Verified(temp,setup.Length,new string('0',64)),"checksum");
            using (var locked = Updater.Verified(temp,setup.Length,digest)) {
                try { File.WriteAllBytes(temp,setup); throw new Exception("Checked file not locked"); }
                catch (IOException) {}
            }
        } finally { File.Delete(temp); }
        Console.WriteLine("Passed offline listing, asset trust, manifest, redirect host, size, cancellation and locked-file tests.");
    }
}
