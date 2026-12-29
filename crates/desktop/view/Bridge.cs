using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Web.Script.Serialization;
using System.Windows;
using System.Threading;
using System.Windows.Threading;
using System.Collections.Concurrent;
using System.IO;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View : Window {
 [UnmanagedFunctionPointer(CallingConvention.Winapi)]
 delegate IntPtr Core([MarshalAs(UnmanagedType.LPWStr)]string data,int count);
 static Core core;
 static D Call(object request){
  var js=new JavaScriptSerializer(){MaxJsonLength=16777216};
  var data=js.Serialize(request);
  var p=core(data,data.Length);
  if(p==IntPtr.Zero) throw new InvalidOperationException("Command too large");
  try{return js.Deserialize<D>(Marshal.PtrToStringUni(p));}finally{Marshal.FreeCoTaskMem(p);}
 }
 public static int Run(string addr){
  try{
   AppContext.SetSwitch("Switch.System.Windows.DoNotScaleForDpiChanges",false);
   core=(Core)Marshal.GetDelegateForFunctionPointer(new IntPtr(long.Parse(addr)),typeof(Core));
   var application=new Application();
   var view=new View();
   #if ACCEPTANCE
   view.Smoke();
#endif
   return application.Run(view);
  }catch(Exception e){
#if ACCEPTANCE
    File.WriteAllText("failure.txt",e.ToString());
#else
    MessageBox.Show(e.ToString(),"RustDeck Systems");
#endif
    return 1;}
 }
 static string S(D d,string key,string def=""){object x;return d!=null&&d.TryGetValue(key,out x)&&x!=null?x.ToString():def;}
 static bool B(D d,string key){return S(d,key)=="True";}
 static D Obj(D d,string key){return d!=null&&d.ContainsKey(key)?d[key] as D:null;}
 static object[] A(D d,string key){if(d==null||!d.ContainsKey(key))return new object[0];var list=d[key] as System.Collections.IList;if(list==null)return new object[0];var values=new object[list.Count];list.CopyTo(values,0);return values;}
 static int I(D d,string key,int def=0){int i;return int.TryParse(S(d,key),out i)?i:def;}
}
}


