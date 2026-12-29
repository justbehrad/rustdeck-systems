$ErrorActionPreference='Continue'
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class S {
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool Get(uint a,uint u,out uint p,uint f);
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool Set(uint a,uint u,IntPtr p,uint f);
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool Rec(uint a,uint u,[In,Out] uint[] p,uint f);
 [DllImport("user32.dll",SetLastError=true)] public static extern bool SetCaretBlinkTime(uint ms);
 [DllImport("user32.dll")] public static extern uint GetCaretBlinkTime();
 [DllImport("kernel32.dll")] public static extern IntPtr LocalFree(IntPtr p);
 [StructLayout(LayoutKind.Sequential)] public struct HC{public uint size,flags;public IntPtr scheme;}
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool High(uint a,uint u,ref HC p,uint f);
 [StructLayout(LayoutKind.Sequential)] public struct SE{public uint size,flags,a,b,c,d,e,f,effect,ms;public IntPtr dll;public uint ord;}
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool Sentry(uint a,uint u,ref SE p,uint f);
 public static string V(uint a){uint v=0xDEAD;return Get(a,0,out v,0)?v.ToString():"E"+Marshal.GetLastWin32Error();}
 public static string W(uint a,uint u,long p){return Set(a,u,new IntPtr(p),3)?"ok":"E"+Marshal.GetLastWin32Error();}
}
'@
function Reg { (Get-ItemProperty 'HKCU:\Control Panel\Desktop').PSObject.Properties|?{$_.Name -notlike 'PS*' -and $_.Value -isnot [byte[]]}|%{"$($_.Name)=$($_.Value)"} }
$t=@(
 @('mouseDock',0x7E,0x7F,5),@('penDock',0x80,0x81,33),@('mouseDragOut',0x84,0x85,25),@('penDragOut',0x86,0x87,35),@('mouseSide',0x88,0x89,60),@('penSide',0x8A,0x8B,61),
 @('saverActive',0x10,0x11,-1),@('saverSecure',0x76,0x77,-1),@('blockSendInput',0x1026,0x1027,-1),@('hungApp',0x78,0x79,6000),@('waitKill',0x7A,0x7B,15000),
 @('foregroundLock',0x2000,0x2001,1234),@('border',5,6,3),@('threadInput',0x104E,0x104F,-1),@('languageBar',0x1050,0x1051,-1),@('imeUi',0x6E,0x6F,-1),
 @('gestureVis',0x201A,0x201B,0),@('penVis',0x201E,0x201F,1),@('contactVis',0x2018,0x2019,1),@('clearType',0x1048,0x1049,-1),@('uiEffects',0x103E,0x103F,-1),@('iconX',13,13,90),@('iconY',24,24,95))
foreach($x in $t){ $n,$g,$s,$new=$x; $v0=[S]::V($g); if($v0 -like 'E*'){"$n get=$v0";continue}
 if($new -eq -1){$new=if($v0 -eq '0'){1}else{0}}
 $before=Reg
 $ui=[S]::W($s,[uint32]$new,0); $a=[S]::V($g); if($a -ne $v0){$c=(Reg|?{$before -notcontains $_}) -join ' '; $r=[S]::W($s,[uint32]$v0,0)}else{$c='';$r='-'}; $ra=[S]::V($g)
 $pv=[S]::W($s,0,$new); $b=[S]::V($g); if($b -ne $v0){$d=(Reg|?{$before -notcontains $_}) -join ' '; $q=[S]::W($s,0,[long]$v0); if([S]::V($g) -ne $v0){$q+=[S]::W($s,[uint32]$v0,0)}}else{$d='';$q='-'}
 "$n was=$v0 want=$new | ui:$ui got=$a back=$ra [$c] | pv:$pv got=$b back=$([S]::V($g)) [$d]"
}
'--- caret'; $c0=[S]::GetCaretBlinkTime(); "was $c0 reg $((Get-ItemProperty 'HKCU:\Control Panel\Desktop').CursorBlinkRate)"; "set $([S]::SetCaretBlinkTime(700)) now $([S]::GetCaretBlinkTime()) reg $((Get-ItemProperty 'HKCU:\Control Panel\Desktop').CursorBlinkRate)"
"new process: $(pwsh -NoProfile -Command 'Add-Type -MemberDefinition ''[DllImport("user32.dll")]public static extern uint GetCaretBlinkTime();'' -Name U -Namespace N; [N.U]::GetCaretBlinkTime()')"
"never $([S]::SetCaretBlinkTime([uint32]::MaxValue)) now $([S]::GetCaretBlinkTime())"; [void][S]::SetCaretBlinkTime($c0)
'--- filter keys'; $f=New-Object 'uint32[]' 6; $f[0]=24; "get $([S]::Rec(0x32,24,$f,0)) $($f -join ',')"; $g=$f.Clone(); $g[2]=1500; "set wait $([S]::Rec(0x33,24,$g,3))"; [void][S]::Rec(0x32,24,$g,0); "$($g -join ',')"; [void][S]::Rec(0x33,24,$f,3)
$g=$f.Clone(); $g[5]=700; "set bounce together $([S]::Rec(0x33,24,$g,3))"; [void][S]::Rec(0x32,24,$g,0); "$($g -join ',')"; [void][S]::Rec(0x33,24,$f,3); [void][S]::Rec(0x32,24,$g,0); "restored $($g -join ',')"
'--- mouse keys'; $m=New-Object 'uint32[]' 7; $m[0]=28; [void][S]::Rec(0x36,28,$m,0); "$($m -join ',')"; $n=$m.Clone(); $n[4]=5; "set ctrl $([S]::Rec(0x37,28,$n,3))"; [void][S]::Rec(0x36,28,$n,0); "$($n -join ',')"; [void][S]::Rec(0x37,28,$m,3)
'--- access timeout'; $a=New-Object 'uint32[]' 3; $a[0]=12; "get $([S]::Rec(0x3C,12,$a,0)) $($a -join ',')"; $b=$a.Clone(); $b[1]=$b[1] -bxor 1; $b[2]=600000; "set $([S]::Rec(0x3D,12,$b,3))"; [void][S]::Rec(0x3C,12,$b,0); "$($b -join ',')"; [void][S]::Rec(0x3D,12,$a,3); [void][S]::Rec(0x3C,12,$b,0); "restored $($b -join ',')"
'--- sound sentry'; $s=New-Object S+SE; $s.size=[Runtime.InteropServices.Marshal]::SizeOf($s); "size $($s.size) get $([S]::Sentry(0x40,$s.size,[ref]$s,0)) flags $($s.flags) effect $($s.effect) dll $($s.dll) ord $($s.ord)"; $k=$s; $k.flags=$k.flags -bor 1; $k.effect=2; "set $([S]::Sentry(0x41,$k.size,[ref]$k,3))"; $k.flags=0;$k.effect=9; [void][S]::Sentry(0x40,$k.size,[ref]$k,0); "now flags $($k.flags) effect $($k.effect)"; [void][S]::Sentry(0x41,$s.size,[ref]$s,3); [void][S]::Sentry(0x40,$k.size,[ref]$k,0); "restored flags $($k.flags) effect $($k.effect)"
'--- contrast'; $h=New-Object S+HC; $h.size=[Runtime.InteropServices.Marshal]::SizeOf($h); "size $($h.size) get $([S]::High(0x42,$h.size,[ref]$h,0)) flags 0x$($h.flags.ToString('x')) scheme '$([Runtime.InteropServices.Marshal]::PtrToStringUni($h.scheme))'"
foreach($bit in 4,8,16){ $j=$h; $j.flags=($h.flags -bxor $bit) -bor 0x1000; $w=[Diagnostics.Stopwatch]::StartNew(); $ok=[S]::High(0x43,$j.size,[ref]$j,3); $ms=$w.ElapsedMilliseconds; $z=New-Object S+HC;$z.size=$h.size;[void][S]::High(0x42,$z.size,[ref]$z,0); $j.flags=$h.flags -bor 0x1000; [void][S]::High(0x43,$j.size,[ref]$j,3); $y=New-Object S+HC;$y.size=$h.size;[void][S]::High(0x42,$y.size,[ref]$y,0); "bit $bit set $ok in $ms ms now 0x$($z.flags.ToString('x')) restored 0x$($y.flags.ToString('x'))" }
"theme before $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme)"
$j=$h; $j.flags=$h.flags -bor 1; $w=[Diagnostics.Stopwatch]::StartNew(); $ok=[S]::High(0x43,$j.size,[ref]$j,3); "contrast on $ok in $($w.ElapsedMilliseconds) ms"; $z=New-Object S+HC;$z.size=$h.size;[void][S]::High(0x42,$z.size,[ref]$z,0); "now 0x$($z.flags.ToString('x')) theme $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme)"; Start-Sleep 5; [void][S]::High(0x42,$z.size,[ref]$z,0); "later 0x$($z.flags.ToString('x')) theme $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme) scheme '$([Runtime.InteropServices.Marshal]::PtrToStringUni($z.scheme))'"
$j=$z; $j.flags=$z.flags -band (-bnot 1); $w.Restart(); $ok=[S]::High(0x43,$j.size,[ref]$j,3); "off $ok in $($w.ElapsedMilliseconds) ms"; Start-Sleep 5; [void][S]::High(0x42,$z.size,[ref]$z,0); "now 0x$($z.flags.ToString('x')) theme $((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes').CurrentTheme)"
'--- explorer values'; $e='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'; (Get-ItemProperty $e).PSObject.Properties|?{$_.Name -notlike 'PS*'}|%{"$($_.Name)=$($_.Value)[$($_.Value.GetType().Name)]"}|Out-String -Width 200
foreach($k in 'Software\Microsoft\Windows\CurrentVersion\Start','Software\Microsoft\Windows\CurrentVersion\Themes\Personalize','Software\Microsoft\Windows\DWM','Software\Microsoft\Shell\USB','Software\Microsoft\Windows\CurrentVersion\Feeds\DSB','Software\Microsoft\TabletTip\1.7','Software\Microsoft\input\Settings','Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers'){ "[$k] " + (((Get-ItemProperty "HKCU:\$k" -ErrorAction SilentlyContinue).PSObject.Properties|?{$_.Name -notlike 'PS*' -and $_.Value -isnot [byte[]]}|%{"$($_.Name)=$($_.Value)"}) -join ' ') }
"AutoColorization=$((Get-ItemProperty 'HKCU:\Control Panel\Desktop').AutoColorization)"
