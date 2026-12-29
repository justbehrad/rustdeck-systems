$ErrorActionPreference='Continue'
New-Item -ItemType Directory -Force lab-out | Out-Null
$code=@'
using System; using System.Text; using System.Runtime.InteropServices;
public static class P {
 [DllImport("powrprof.dll")] static extern uint PowerGetActiveScheme(IntPtr k, out IntPtr g);
 [DllImport("powrprof.dll")] public static extern uint PowerSetActiveScheme(IntPtr k, ref Guid g);
 [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
 [DllImport("powrprof.dll")] public static extern uint PowerReadACValueIndex(IntPtr k, ref Guid s, ref Guid g, ref Guid p, out uint v);
 [DllImport("powrprof.dll")] public static extern uint PowerReadDCValueIndex(IntPtr k, ref Guid s, ref Guid g, ref Guid p, out uint v);
 [DllImport("powrprof.dll")] public static extern uint PowerWriteACValueIndex(IntPtr k, ref Guid s, ref Guid g, ref Guid p, uint v);
 [DllImport("powrprof.dll")] public static extern uint PowerWriteDCValueIndex(IntPtr k, ref Guid s, ref Guid g, ref Guid p, uint v);
 [DllImport("powrprof.dll")] public static extern uint PowerReadPossibleValue(IntPtr k, ref Guid g, ref Guid p, IntPtr type, uint i, IntPtr buf, ref uint size);
 [DllImport("powrprof.dll")] static extern uint PowerReadPossibleFriendlyName(IntPtr k, ref Guid g, ref Guid p, uint i, byte[] buf, ref uint size);
 [DllImport("powrprof.dll")] static extern uint PowerReadFriendlyName(IntPtr k, IntPtr s, ref Guid g, ref Guid p, byte[] buf, ref uint size);
 [DllImport("powrprof.dll")] static extern uint PowerReadDescription(IntPtr k, IntPtr s, ref Guid g, ref Guid p, byte[] buf, ref uint size);
 [DllImport("powrprof.dll")] static extern uint PowerReadValueUnitsSpecifier(IntPtr k, ref Guid g, ref Guid p, byte[] buf, ref uint size);
 [DllImport("powrprof.dll")] public static extern uint PowerReadValueMin(IntPtr k, ref Guid g, ref Guid p, out uint v);
 [DllImport("powrprof.dll")] public static extern uint PowerReadValueMax(IntPtr k, ref Guid g, ref Guid p, out uint v);
 [DllImport("powrprof.dll")] public static extern uint PowerReadSettingAttributes(ref Guid g, ref Guid p);
 [DllImport("powrprof.dll")] public static extern uint PowerSettingAccessCheck(uint a, IntPtr g);
 [DllImport("powrprof.dll", EntryPoint="PowerSettingAccessCheck")] public static extern uint Check(uint a, ref Guid g);
 [DllImport("powrprof.dll")] public static extern uint PowerEnumerate(IntPtr k, IntPtr s, IntPtr g, uint a, uint i, byte[] buf, ref uint size);
 [DllImport("powrprof.dll")] public static extern uint PowerGetUserConfiguredACPowerMode(out Guid g);
 [DllImport("powrprof.dll")] public static extern uint PowerGetUserConfiguredDCPowerMode(out Guid g);
 [DllImport("powrprof.dll")] public static extern uint PowerSetUserConfiguredACPowerMode(ref Guid g);
 [DllImport("powrprof.dll")] public static extern uint PowerSetUserConfiguredDCPowerMode(ref Guid g);
 [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern IntPtr LoadLibraryExW(string n, IntPtr f, uint fl);
 [DllImport("kernel32.dll", CharSet=CharSet.Ansi, SetLastError=true)] public static extern IntPtr GetProcAddress(IntPtr m, string n);
 public static Guid Active(){ IntPtr p; uint r=PowerGetActiveScheme(IntPtr.Zero, out p); if(r!=0) return Guid.Empty; Guid g=(Guid)Marshal.PtrToStructure(p,typeof(Guid)); LocalFree(p); return g; }
 static string S(byte[] b,uint n){ return Encoding.Unicode.GetString(b,0,(int)n).TrimEnd('\0'); }
 public static string Name(Guid g, Guid p){ byte[] b=new byte[4096]; uint n=4096; uint r=PowerReadFriendlyName(IntPtr.Zero,IntPtr.Zero,ref g,ref p,b,ref n); return r==0?S(b,n):"("+r+")"; }
 public static string Desc(Guid g, Guid p){ byte[] b=new byte[8192]; uint n=8192; uint r=PowerReadDescription(IntPtr.Zero,IntPtr.Zero,ref g,ref p,b,ref n); return r==0?S(b,n):"("+r+")"; }
 public static string Unit(Guid g, Guid p){ byte[] b=new byte[512]; uint n=512; uint r=PowerReadValueUnitsSpecifier(IntPtr.Zero,ref g,ref p,b,ref n); return r==0?S(b,n):"-"; }
 public static string Options(Guid g, Guid p){ var o=new StringBuilder(); for(uint i=0;i<8;i++){ uint z=0; uint v=PowerReadPossibleValue(IntPtr.Zero,ref g,ref p,IntPtr.Zero,i,IntPtr.Zero,ref z); byte[] b=new byte[1024]; uint n=1024; uint r=PowerReadPossibleFriendlyName(IntPtr.Zero,ref g,ref p,i,b,ref n); if(r!=0&&v!=0){ o.Append(" end:"+v); break;} o.Append(" "+i+"="+(r==0?S(b,n):"("+r+")")+(v==0?"":"!"+v)); } return o.ToString(); }
 public static string Range(Guid g, Guid p){ uint a,b; uint r=PowerReadValueMin(IntPtr.Zero,ref g,ref p,out a); uint q=PowerReadValueMax(IntPtr.Zero,ref g,ref p,out b); return r==0&&q==0? a+".."+b : "-"; }
 public static string Now(Guid s, Guid g, Guid p){ uint a,d; uint r=PowerReadACValueIndex(IntPtr.Zero,ref s,ref g,ref p,out a); uint q=PowerReadDCValueIndex(IntPtr.Zero,ref s,ref g,ref p,out d); return (r==0?a.ToString():"("+r+")")+"/"+(q==0?d.ToString():"("+q+")"); }
 public static string Schemes(){ var o=new StringBuilder(); for(uint i=0;i<32;i++){ byte[] b=new byte[16]; uint n=16; uint r=PowerEnumerate(IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,16,i,b,ref n); if(r!=0){ o.Append(" end:"+r); break;} o.Append(" "+new Guid(b)); } return o.ToString(); }
}
'@
Add-Type -TypeDefinition $code
$z=[IntPtr]::Zero
"build $([Environment]::OSVersion.Version) user $([Environment]::UserName)"
powercfg /list | Where-Object { $_ }
"schemes:$([P]::Schemes())"
"exports: " + (('PowerGetUserConfiguredACPowerMode','PowerSetUserConfiguredACPowerMode','PowerGetUserConfiguredDCPowerMode','PowerSetUserConfiguredDCPowerMode','PowerNoSuchName') | ForEach-Object { $m=[P]::LoadLibraryExW('powrprof.dll',$z,0x800); "$_=" + ([P]::GetProcAddress($m,$_) -ne $z) }) 
$bat='e73a048d-bf27-4f12-9731-8b2076e8891f';$slp='238c9fa8-0aad-41ed-83f4-97be242c8f20';$no='fea3413e-7e05-4911-9a71-700331f1c294';$btn='4f971e89-eebd-4455-a8de-9e59040e7347';$cpu='54533251-82be-4824-96c1-47b60b740d00';$es='de830923-a562-41af-a086-e3a2c6bad2da';$vid='7516b95f-f776-4464-8c53-06167f40cc99'
$c=@(
@('critLevel',$bat,'9a66d8d7-4ff7-4ef9-b5a2-5a326ca2a469'),@('lowLevel',$bat,'8183ba9a-e910-48da-8769-14ae6dc1170a'),@('critAction',$bat,'637ea02f-bbcb-4015-8e2c-a1c7b9c0b546'),@('lowAction',$bat,'d8742dcb-3e6a-4b3c-b3fe-374623cdcf06'),@('critFlags',$bat,'5dbb7c9f-38e9-40d2-9749-4f8a0e9f640f'),@('lowFlags',$bat,'bcded951-187b-4d05-bccc-f7e51960c258'),@('reserve',$bat,'f3c5027d-cd16-4930-aa6b-90db844a8f00'),
@('unattended',$slp,'7bc4a2f9-d8fc-4469-b07b-33eb785aaca0'),@('hybrid',$slp,'94ac6d29-73ce-41a6-809f-6363ba21b47e'),@('away',$slp,'25dfa149-5dd1-4736-b5ab-e8a37b5b8187'),@('standbyStates',$slp,'abfc2519-3608-4c2a-94ea-171b0ed546ab'),@('systemRequired',$slp,'a4b195f5-8225-47d8-8012-9d41369786e2'),
@('lockOnWake',$no,'0e796bdb-100d-47d6-a2d5-f7d2daa51f51'),@('connStandby',$no,'f15576e8-98b7-4186-b944-eafa664402d9'),@('deviceIdle',$no,'4faab71a-92e5-4726-b531-224559672d19'),
@('lidOpen',$btn,'99ff10e7-23b1-4c07-a9d1-5c3206d741b4'),@('forcedOff',$btn,'833a6b62-dfa4-46d1-82f8-e09e34d029d6'),@('uiButton',$btn,'a7066653-8d6c-40a8-910e-a1f54b84c7e5'),
@('cooling',$cpu,'94d3a615-a899-4ac5-ae2b-e4d8f634367f'),@('freqMax',$cpu,'75b0ae3f-bce0-45a7-8c89-c9611c25e100'),@('freqMax1',$cpu,'75b0ae3f-bce0-45a7-8c89-c9611c25e101'),@('parkMin',$cpu,'0cc5b647-c1df-4637-891a-dec35c318583'),@('parkMax',$cpu,'ea062031-0e34-4ff1-9b6d-eb1059334028'),
@('saverPolicy',$es,'5c5bb349-ad29-4ee2-9d0b-2b25270f7a81'),@('displayRequired',$vid,'a9ceb8da-cd46-44fb-a98b-02af69de4623'),@('gpu','5fb4938d-1ee8-4b0f-9a3c-5036b0ab995c','dd848b2a-8a5d-4451-9ae2-39cd41658f6c'),
@('usb','2a737441-1930-4402-8d77-b2bebba308a3','48e6b7a6-50f5-4782-a5d4-53bb8f07e226'),@('wifi','19cbb8fa-5279-450e-9fac-8a3d5fedd0c1','12bbebe6-58d6-4636-95bb-3217ef867c1a'),@('share','9596fb26-9850-41fd-ac3e-f7c3c00afd4b','03680956-93bc-4294-bba6-4e0f09bb717f'),@('video','9596fb26-9850-41fd-ac3e-f7c3c00afd4b','34c7b99f-9a6d-4b3c-8dc7-b6693b78cef4'))
$s=[P]::Active()
"active $s"
"--- candidates: label | name | hidden | ac/dc | range unit | options"
foreach($x in $c){ $g=[Guid]$x[1];$p=[Guid]$x[2]
 "$($x[0]) | $([P]::Name($g,$p)) | h$([P]::PowerReadSettingAttributes([ref]$g,[ref]$p)) | $([P]::Now($s,$g,$p)) | $([P]::Range($g,$p)) $([P]::Unit($g,$p)) |$([P]::Options($g,$p))"
 "$($x[0]) | $([P]::Name($g,$p)) | $([P]::Desc($g,$p))" | Out-File -Append -Encoding utf8 lab-out/descriptions.txt }
$std=@{saver='a1841308-3541-4fab-bc81-f71556f20b4a';balanced='381b4222-f694-41f0-9685-ff5bb260df2e';high='8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'}
"--- defaults per plan (ac/dc)"
foreach($n in $std.Keys){ $q=[Guid]$std[$n]; "$n : " + (($c | Select-Object -First 19 | ForEach-Object { "$($_[0])=$([P]::Now($q,[Guid]$_[1],[Guid]$_[2]))" }) -join ' ') }
"--- mode"
function Mode { $a=[Guid]::NewGuid();$d=[Guid]::NewGuid(); $r=[P]::PowerGetUserConfiguredACPowerMode([ref]$a); $q=[P]::PowerGetUserConfiguredDCPowerMode([ref]$d); "ac($r)=$($a.ToString().Substring(0,8)) dc($q)=$($d.ToString().Substring(0,8))" }
$ma=[Guid]::Empty;$md=[Guid]::Empty;[void][P]::PowerGetUserConfiguredACPowerMode([ref]$ma);[void][P]::PowerGetUserConfiguredDCPowerMode([ref]$md)
"start $(Mode)"
$modes=@('961cc777-2547-4f9d-8174-7d86181b8a7a','00000000-0000-0000-0000-000000000000','ded574b5-45a0-4f42-8737-46345c09c238','11111111-2222-3333-4444-555555555555')
foreach($n in 'balanced','high','saver'){ $q=[Guid]$std[$n]; $r=[P]::PowerSetActiveScheme($z,[ref]$q); $now=[P]::Active(); "plan $n set=$r now=$now same=$($now -eq $q)"
 foreach($m in $modes){ $v=[Guid]$m; $r=[P]::PowerSetUserConfiguredACPowerMode([ref]$v); $t=[P]::PowerSetUserConfiguredDCPowerMode([ref]$v); "  $($m.Substring(0,8)) setac=$r setdc=$t -> $(Mode)" } 
 [void][P]::PowerSetUserConfiguredACPowerMode([ref]$ma);[void][P]::PowerSetUserConfiguredDCPowerMode([ref]$md) }
$r=[P]::PowerSetActiveScheme($z,[ref]$s); "restored plan $r $([P]::Active()) mode $(Mode)"
$bad=[Guid]'12345678-0000-0000-0000-000000000000'; "unknown plan: $([P]::PowerSetActiveScheme($z,[ref]$bad)) active $([P]::Active())"
"--- access"
"active scheme check $([P]::PowerSettingAccessCheck(19,$z))"
$k='HKLM:\SOFTWARE\Policies\Microsoft\Power\PowerSettings'; New-Item -Force $k | Out-Null; Set-ItemProperty $k ActivePowerScheme $std.high
"with an active plan policy: check $([P]::PowerSettingAccessCheck(19,$z)), active $([P]::Active()), set balanced $(($q=[Guid]$std.balanced) -as [string]) = $([P]::PowerSetActiveScheme($z,[ref]$q)) -> $([P]::Active())"
Remove-ItemProperty $k ActivePowerScheme; "policy removed: check $([P]::PowerSettingAccessCheck(19,$z)) active $([P]::Active())"
$g=[Guid]$bat;$p=[Guid]'8183ba9a-e910-48da-8769-14ae6dc1170a'; New-Item -Force "$k\$p" | Out-Null; New-ItemProperty "$k\$p" DCSettingIndex -PropertyType DWord -Value 33 | Out-Null
"with a low level policy of 33: check dc $([P]::Check(1,[ref]$p)) ac $([P]::Check(0,[ref]$p)) read $([P]::Now($s,$g,$p)) write $([P]::PowerWriteDCValueIndex($z,[ref]$s,[ref]$g,[ref]$p,12)) -> $([P]::Now($s,$g,$p))"
Remove-Item -Recurse "$k\$p"; "policy removed: $([P]::Now($s,$g,$p))"
"--- contradictions accepted by Windows?"
$l=[Guid]'9a66d8d7-4ff7-4ef9-b5a2-5a326ca2a469'; $was=[P]::Now($s,$g,$l); "critical 60 over low: $([P]::PowerWriteDCValueIndex($z,[ref]$s,[ref]$g,[ref]$l,60)) -> crit $([P]::Now($s,$g,$l)) low $([P]::Now($s,$g,$p)); over 100: $([P]::PowerWriteDCValueIndex($z,[ref]$s,[ref]$g,[ref]$l,150)) -> $([P]::Now($s,$g,$l)); back $([P]::PowerWriteDCValueIndex($z,[ref]$s,[ref]$g,[ref]$l,[uint32]$was.Split('/')[1])) $([P]::Now($s,$g,$l))"
powercfg /setactive $s
"--- time"
$w=[Diagnostics.Stopwatch]::StartNew(); 1..200 | ForEach-Object { [void][P]::Active() }; "active x200 $($w.ElapsedMilliseconds) ms"
$w.Restart(); 1..200 | ForEach-Object { [void][P]::Schemes() }; "schemes x200 $($w.ElapsedMilliseconds) ms"
$w.Restart(); $a=[Guid]::Empty; 1..200 | ForEach-Object { [void][P]::PowerGetUserConfiguredACPowerMode([ref]$a) }; "mode x200 $($w.ElapsedMilliseconds) ms"
powercfg /a | Where-Object { $_ } | Select-Object -First 14
powercfg /qh > lab-out/qh.txt; powercfg /q > lab-out/q.txt; powercfg /aliases > lab-out/aliases.txt
