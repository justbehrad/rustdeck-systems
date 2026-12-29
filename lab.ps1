Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class S { [StructLayout(LayoutKind.Sequential)] public struct HC{public uint size,flags;public IntPtr scheme;}
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool High(uint a,uint u,ref HC p,uint f);
 public static string G(){HC h=new HC();h.size=16;High(0x42,16,ref h,0);return "0x"+h.flags.ToString("x")+" at "+h.scheme.ToString("x")+" '"+Marshal.PtrToStringUni(h.scheme)+"'";} }
'@
1..4|%{[S]::G()}; "theme $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme)"; Start-Sleep 6; [S]::G(); "theme $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme)"
"--- alignment again"; Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes; $adv='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
Add-Type -MemberDefinition '[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr SendMessageTimeoutW(IntPtr h,uint m,IntPtr w,string l,uint f,uint t,out IntPtr r);' -Name T -Namespace N
function Start0 { $r=[System.Windows.Automation.AutomationElement]::RootElement.FindFirst('Children',(New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ClassNameProperty,'Shell_TrayWnd'))); $b=$r.FindFirst('Descendants',(New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::AutomationIdProperty,'StartButton'))); [int]$b.Current.BoundingRectangle.Left }
"start at $(Start0)"; foreach($v in 0,1,0){ Set-ItemProperty $adv TaskbarAl $v -Type DWord; $r=[IntPtr]::Zero; [void][N.T]::SendMessageTimeoutW([IntPtr]0xffff,0x1a,[IntPtr]::Zero,'TraySettings',2,500,[ref]$r); foreach($t in 1,3,3){Start-Sleep $t; "TaskbarAl=$v start at $(Start0)"} }
Stop-Process -Name explorer -Force; Start-Sleep 8; "after a restart of Explorer with 0: start at $(Start0)"
