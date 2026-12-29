# Lab only. Installs a WMI stand-in for a built-in panel in a namespace of its own: the class names, types and method
# of the display driver (as printed by the lab) for the monitor of this machine. Then runs the opt-in checks.
$ErrorActionPreference='Continue'
$dir=Join-Path $env:RUNNER_TEMP 'panel'; New-Item -ItemType Directory -Force $dir | Out-Null
$fx='C:\Windows\Microsoft.NET\Framework64\v4.0.30319'
@'
using System; using System.Collections; using System.ComponentModel; using System.IO; using System.Management.Instrumentation; using System.Threading;
[assembly: WmiConfiguration(@"root\RustDeckLab", HostingModel = ManagementHostingModel.Decoupled)]
namespace Lab {
 [RunInstaller(true)] public class Setup : DefaultManagementInstaller { }
 public static class Store { public static string Name; public static string Log; public static byte Value = 40; public static byte[] List; }
 [ManagementEntity(Name = "WmiMonitorBrightness")]
 public class Reading {
  [ManagementKey] public string InstanceName { get { return Store.Name; } }
  [ManagementProbe] public bool Active { get { return true; } }
  [ManagementProbe] public byte CurrentBrightness { get { return Store.Value; } }
  [ManagementProbe] public uint Levels { get { return (uint)Store.List.Length; } }
  [ManagementProbe] public byte[] Level { get { return Store.List; } }
  [ManagementEnumerator] public static IEnumerable All() { yield return new Reading(); }
  [ManagementBind] public static Reading Bind([ManagementName("InstanceName")] string name) { return new Reading(); }
 }
 [ManagementEntity(Name = "WmiMonitorBrightnessMethods")]
 public class Methods {
  [ManagementKey] public string InstanceName { get { return Store.Name; } }
  [ManagementProbe] public bool Active { get { return true; } }
  [ManagementEnumerator] public static IEnumerable All() { yield return new Methods(); }
  [ManagementBind] public static Methods Bind([ManagementName("InstanceName")] string name) { return new Methods(); }
  [ManagementTask] public void WmiSetBrightness(uint Timeout, byte Brightness) {
   File.AppendAllText(Store.Log, "WmiSetBrightness(Timeout " + Timeout + ", Brightness " + Brightness + ")\r\n"); Store.Value = Brightness; }
 }
 public static class Program { public static void Main(string[] a) {
  Store.Name = a[0]; Store.Log = a[1]; int step = int.Parse(a[2]); Store.List = new byte[100 / step + 1];
  for (int i = 0; i < Store.List.Length; i++) Store.List[i] = (byte)(i * step);
  InstrumentationManager.RegisterAssembly(typeof(Program).Assembly); Console.WriteLine("ready"); Thread.Sleep(600000); } }
}
'@ | Set-Content "$dir\panel.cs" -Encoding utf8
& "$fx\csc.exe" /nologo /platform:x64 "/out:$dir\panel.exe" /r:System.Management.dll /r:System.Management.Instrumentation.dll /r:System.Configuration.Install.dll "$dir\panel.cs"
"csc $LASTEXITCODE"
New-CimInstance -Namespace root -ClassName __Namespace -Property @{Name='RustDeckLab'} -ErrorAction SilentlyContinue | Out-Null
& "$fx\InstallUtil.exe" /LogFile= /ShowCallStack "$dir\panel.exe" 2>&1 | Select-Object -Last 12
$name=(Get-PnpDevice -Class Monitor -PresentOnly | Select-Object -First 1).InstanceId+'_0'
$env:RUSTDECK_PANEL='root\RustDeckLab'
foreach($step in 1,10){
 "--- stand-in with steps of $step for $name"
 $p=Start-Process "$dir\panel.exe" -ArgumentList "`"$name`"","`"$dir\calls$step.txt`"",$step -PassThru -RedirectStandardOutput "$dir\out.txt" -RedirectStandardError "$dir\err.txt" -WindowStyle Hidden
 Start-Sleep 4; Get-Content "$dir\out.txt","$dir\err.txt"
 Get-CimInstance -Namespace root/RustDeckLab -ClassName WmiMonitorBrightness | Select-Object InstanceName,Active,CurrentBrightness,Levels | Format-List | Out-String -Stream | Where-Object { $_ }
 cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_panel 2>&1 | Select-String -NotMatch 'Compiling|Finished|Running|Doc-tests|^\s*$' | ForEach-Object { $_.Line }
 Get-Content "$dir\calls$step.txt"
 Stop-Process -Id $p.Id -Force; Start-Sleep 1
}
'--- the real module'
cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_screen live_display_text 2>&1 | Select-String -NotMatch 'Compiling|Finished|Running|Doc-tests|^\s*$' | ForEach-Object { $_.Line }
& "$fx\InstallUtil.exe" /u /LogFile= "$dir\panel.exe" 2>&1 | Select-Object -Last 3
