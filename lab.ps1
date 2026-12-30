# Saves a proxy server, a bypass list and a script address through WinINet, all of them turned off. Loopback only.
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class W {
 [StructLayout(LayoutKind.Sequential)] struct O{public int what;public IntPtr v;} // The union holds a FILETIME, 8 bytes.
 [StructLayout(LayoutKind.Sequential)] struct L{public int size;public IntPtr conn;public int n;public int err;public IntPtr p;}
 [DllImport("wininet.dll",SetLastError=true)] static extern bool InternetSetOptionW(IntPtr h,int o,ref L l,int n);
 [DllImport("wininet.dll",SetLastError=true)] static extern bool InternetQueryOptionW(IntPtr h,int o,ref L l,ref int n);
 static L List(IntPtr p,int n){return new L{size=Marshal.SizeOf(typeof(L)),n=n,p=p};}
 public static string Set(int flags,string server,string bypass,string script){
  var a=new[]{new O{what=1,v=(IntPtr)flags},new O{what=2,v=Marshal.StringToHGlobalUni(server)},new O{what=3,v=Marshal.StringToHGlobalUni(bypass)},new O{what=4,v=Marshal.StringToHGlobalUni(script)}};
  int s=Marshal.SizeOf(typeof(O));IntPtr m=Marshal.AllocHGlobal(s*4);for(int i=0;i<4;i++)Marshal.StructureToPtr(a[i],IntPtr.Add(m,i*s),false);
  var l=List(m,4);return InternetSetOptionW(IntPtr.Zero,75,ref l,l.size)?"set":"error "+Marshal.GetLastWin32Error();
 }
 public static string Get(){
  int[] w={10,2,3,4};var o=new StringBuilder();int s=Marshal.SizeOf(typeof(O));
  foreach(int k in w){IntPtr m=Marshal.AllocHGlobal(s);Marshal.StructureToPtr(new O{what=k},m,false);var l=List(m,1);int n=l.size;bool ok=InternetQueryOptionW(IntPtr.Zero,75,ref l,ref n);var r=(O)Marshal.PtrToStructure(m,typeof(O));
   o.Append(k==10?"flags "+(r.v.ToInt64()&0xffffffff):" | "+(r.v==IntPtr.Zero?"none":Marshal.PtrToStringUni(r.v)));if(!ok)o.Append(" error "+Marshal.GetLastWin32Error());}
  return o.ToString();
 }
}
'@
function Reg { $k='HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings'; $p=Get-ItemProperty $k; $b=(Get-ItemProperty "$k\Connections" -ErrorAction SilentlyContinue).DefaultConnectionSettings; "registry: enable $($p.ProxyEnable) server $($p.ProxyServer) bypass $($p.ProxyOverride) script $($p.AutoConfigURL) blob flags $(if($b){$b[8]}) length $($b.Length)" }
"after the test: $([W]::Get())"; Reg
"remove the addresses: $([W]::Set(1,$null,$null,$null))"
"now: $([W]::Get())"; Reg
$env:RUSTDECK_DISPOSABLE_ACCOUNT="yes";$env:RUSTDECK_ONLY="proxy.autoDetect,proxy.server,proxy.script"
cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 write_and_restore 2>&1|Select-String "proxy|restored"
