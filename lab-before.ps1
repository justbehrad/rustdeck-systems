# A fresh server account has no screen saver wait time and an unusual foreground lock. Give both a normal value first.
Add-Type -MemberDefinition '[DllImport("user32.dll",SetLastError=true)]public static extern bool SystemParametersInfoW(uint a,uint u,IntPtr p,uint f);' -Name U -Namespace N
"saver wait $([N.U]::SystemParametersInfoW(15,600,0,3)) lock $([N.U]::SystemParametersInfoW(0x2001,0,200000,3))"
