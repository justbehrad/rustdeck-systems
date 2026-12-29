Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class S { [StructLayout(LayoutKind.Sequential)] public struct HC{public uint size,flags;public IntPtr scheme;}
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool High(uint a,uint u,ref HC p,uint f);
 public static string G(){HC h=new HC();h.size=16;High(0x42,16,ref h,0);return "0x"+h.flags.ToString("x")+" at "+h.scheme.ToString("x")+" '"+Marshal.PtrToStringUni(h.scheme)+"'";} }
'@
1..4|%{[S]::G()}; "theme $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme)"; Start-Sleep 6; [S]::G(); "theme $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme)"
