# Clicks through an installer like a person does, on a desktop of its own (nothing shows on the screen), and photographs every page.
#   powershell -File walk.ps1 <setup.exe> <folder for the pictures> [-Lock <file>] [-Folder <path>] [-Max 0]      prints each page's title, words and buttons
# -Lock holds that file open, as a DAW does, until the installer says so; then lets go and clicks again. -Folder types that into the folder box first. -Max 0 only looks: no click.
param([string]$Exe,[string]$Out,[string]$Lock="",[string]$Folder="",[int]$Max=12)
$ErrorActionPreference='Stop'
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;using System.Text;using System.Threading;using System.Collections.Generic;using System.Runtime.InteropServices;using System.Drawing;using System.Drawing.Imaging;
public static class Walk{
 delegate bool EnumP(IntPtr h,IntPtr l);
 [DllImport("user32",CharSet=CharSet.Unicode,SetLastError=true)]static extern IntPtr CreateDesktop(string n,IntPtr a,IntPtr b,int f,uint acc,IntPtr s);
 [DllImport("user32")]static extern bool CloseDesktop(IntPtr d);
 [DllImport("user32")]static extern bool SetThreadDesktop(IntPtr d);
 [DllImport("user32")]static extern bool EnumDesktopWindows(IntPtr d,EnumP p,IntPtr l);
 [DllImport("user32")]static extern bool EnumChildWindows(IntPtr w,EnumP p,IntPtr l);
 [DllImport("user32")]static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32")]static extern bool IsWindowEnabled(IntPtr h);
 [DllImport("user32",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
 [DllImport("user32",CharSet=CharSet.Unicode)]static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr w,StringBuilder l,uint f,uint t,out IntPtr r);
 [DllImport("user32")]static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
 [DllImport("user32")]static extern bool PrintWindow(IntPtr h,IntPtr dc,uint f);
 struct RECT{public int L,T,R,B;} [DllImport("user32")]static extern bool GetWindowRect(IntPtr h,out RECT r);
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]struct SI{public int cb;public string r,desk,title;public int x,y,xs,ys,xc,yc,fa,fl;public short sw,r2;public IntPtr r3,i,o,e;}
 [StructLayout(LayoutKind.Sequential)]struct PI{public IntPtr p,t;public int pid,tid;}
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool CreateProcess(string a,StringBuilder c,IntPtr pa,IntPtr ta,bool inh,uint f,IntPtr env,string dir,ref SI si,out PI pi);
 [DllImport("kernel32")]static extern uint WaitForSingleObject(IntPtr h,uint ms);
 [DllImport("kernel32")]static extern bool GetExitCodeProcess(IntPtr h,out uint c);
 static string Text(IntPtr h){var s=new StringBuilder(4096);IntPtr r;SendMessageTimeout(h,13,(IntPtr)4096,s,2,2000,out r);return s.ToString();}
 static string Cls(IntPtr h){var s=new StringBuilder(256);GetClassName(h,s,256);return s.ToString();}
 public static List<string> Log=new List<string>();
 static void Shot(IntPtr h,string f){RECT r;GetWindowRect(h,out r);if(r.R-r.L<20)return;using(var b=new Bitmap(r.R-r.L,r.B-r.T))using(var g=Graphics.FromImage(b)){var d=g.GetHdc();PrintWindow(h,d,2);g.ReleaseHdc(d);b.Save(f,ImageFormat.Png);}}
 static System.IO.FileStream held;
 static string typed="";
 [DllImport("user32",CharSet=CharSet.Unicode)]static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,string l);
 public static int Run(string exe,string dir,string lck,string folder,int max){typed=folder;if(lck!="")held=System.IO.File.Open(lck,System.IO.FileMode.Open,System.IO.FileAccess.Read,System.IO.FileShare.Read);int code=-1;var t=new Thread(()=>{code=Go(exe,dir,max);});t.Start();t.Join();return code;}
 static int Go(string exe,string dir,int max){
  string dn="slimewalk"+Environment.TickCount;IntPtr dk=CreateDesktop(dn,IntPtr.Zero,IntPtr.Zero,0,0x10000000,IntPtr.Zero);if(dk==IntPtr.Zero||!SetThreadDesktop(dk)){Log.Add("no hidden desktop");return -2;}
  var si=new SI();si.cb=Marshal.SizeOf(si);si.desk=dn;PI pi;if(!CreateProcess(null,new StringBuilder("\""+exe+"\""),IntPtr.Zero,IntPtr.Zero,false,0,IntPtr.Zero,null,ref si,out pi)){Log.Add("did not start "+Marshal.GetLastWin32Error());return -3;}
  string last="";int page=0;var end=DateTime.Now.AddSeconds(90);
  while(DateTime.Now<end&&page<=max){
   if(WaitForSingleObject(pi.p,150)==0)break;
   var tops=new List<IntPtr>();EnumDesktopWindows(dk,(h,l)=>{if(IsWindowVisible(h)&&(Cls(h).StartsWith("TWizardForm")||Cls(h)=="#32770"||Cls(h).Contains("Form")))tops.Add(h);return true;},IntPtr.Zero);
   foreach(var w in tops){var words=new List<string>();var btn=new List<KeyValuePair<string,IntPtr>>();
    if(typed!="")EnumChildWindows(w,(h,l)=>{if(typed!=""&&IsWindowVisible(h)&&Cls(h).Contains("Edit")){SendMessage(h,12,IntPtr.Zero,typed);typed="";Thread.Sleep(200);}return true;},IntPtr.Zero);
    EnumChildWindows(w,(h,l)=>{if(!IsWindowVisible(h))return true;string c=Cls(h),x=Text(h).Replace("\r"," ").Replace("\n"," ");if(x=="")return true;if(c.Contains("Button")){btn.Add(new KeyValuePair<string,IntPtr>(x.Replace("&",""),IsWindowEnabled(h)?h:IntPtr.Zero));}else words.Add(x);return true;},IntPtr.Zero);
    string bs="";foreach(var b in btn)bs+="["+b.Key+(b.Value==IntPtr.Zero?" (off)":"")+"] ";string key=Text(w)+" | "+string.Join(" / ",words)+" | "+bs;
    if(key==last)continue;last=key;Thread.Sleep(350);page++;Log.Add("page "+page+": "+key);Shot(w,System.IO.Path.Combine(dir,"page"+page+".png"));
    if(held!=null&&key.Contains("is open in your music program")){held.Close();held=null;Log.Add("   (the music program is closed)");}
    if(max==0)break;
    foreach(var want in new[]{"Install","Next","OK","Yes","Finish","Done","Close"}){bool did=false;foreach(var b in btn)if(b.Value!=IntPtr.Zero&&b.Key.StartsWith(want)){Log.Add("   click "+b.Key);PostMessage(b.Value,0xF5,IntPtr.Zero,IntPtr.Zero);did=true;break;}if(did)break;}
   }}
  uint ec=999;if(WaitForSingleObject(pi.p,5000)==0)GetExitCodeProcess(pi.p,out ec);else{Log.Add("still open at the end");System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("taskkill","/T /F /PID "+pi.pid){CreateNoWindow=true,UseShellExecute=false}).WaitForExit();}return (int)ec;}
}
'@
New-Item -ItemType Directory -Force $Out | Out-Null
$code=[Walk]::Run($Exe,$Out,$Lock,$Folder,$Max); [Walk]::Log; "exit $code"; exit $code
