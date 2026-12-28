# Pergunta ao Windows o que os programas perguntam sobre a barra de tarefas. Rodar com e sem a Isle Bar aberta: as
# respostas devem ser as mesmas. Nao abre, fecha nem muda nada; so cria um icone de teste por um instante.
Add-Type -A System.Windows.Forms,System.Drawing
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public class Q{
[ComImport,Guid("56FDF342-FD6D-11d0-958A-006097C9A090"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]interface ITL{[PreserveSig]int HrInit();}
public static string Init(){var o=Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("56FDF344-FD6D-11d0-958A-006097C9A090")));return "0x"+((ITL)o).HrInit().ToString("X8");}
[StructLayout(LayoutKind.Sequential)]public struct R{public int L,T,Ri,B;public override string ToString(){return L+","+T+" a "+Ri+","+B;}}
[StructLayout(LayoutKind.Sequential)]struct ABD{public int cb;public IntPtr h;public uint m,e;public R r;public IntPtr l;}
[DllImport("shell32.dll")]static extern UIntPtr SHAppBarMessage(uint m,ref ABD d);
public static string Bar(uint m,uint edge){var d=new ABD();d.cb=Marshal.SizeOf(d);d.e=edge;var x=SHAppBarMessage(m,ref d);return x+(m==5?" borda "+d.e+" "+d.r:"");}
[StructLayout(LayoutKind.Sequential)]struct NII{public int cb;public IntPtr h;public uint id;public Guid g;}
[DllImport("shell32.dll")]static extern int Shell_NotifyIconGetRect(ref NII i,out R r);
public static string Rect(IntPtr h,uint id){var n=new NII();n.cb=Marshal.SizeOf(n);n.h=h;n.id=id;R r;int hr=Shell_NotifyIconGetRect(ref n,out r);return "0x"+hr.ToString("X8")+(r.Ri-r.L>0?" com lugar":" sem lugar");}
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindowEx(IntPtr p,IntPtr a,string c,string t);
[DllImport("user32.dll")]static extern bool GetWindowRect(IntPtr h,out R r);
[DllImport("user32.dll")]static extern int GetWindowThreadProcessId(IntPtr h,out int p);
[DllImport("user32.dll")]static extern IntPtr MonitorFromWindow(IntPtr h,int f);
[DllImport("user32.dll")]static extern int GetDpiForWindow(IntPtr h);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern uint RegisterWindowMessage(string s);
[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();
[DllImport("advapi32.dll")]static extern bool OpenProcessToken(IntPtr p,uint a,out IntPtr t);
[DllImport("advapi32.dll")]static extern bool GetTokenInformation(IntPtr t,int c,out int v,int l,out int r);
[DllImport("user32.dll",SetLastError=true)]static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr w,IntPtr l,uint f,uint t,out IntPtr r);
static IntPtr Tray(){return FindWindowEx(IntPtr.Zero,IntPtr.Zero,"Shell_TrayWnd",null);}
static string Pos(IntPtr h){R r;return h==IntPtr.Zero?"nao existe":GetWindowRect(h,out r)?r.ToString():"erro";}
public static string TrayPos(){return Pos(Tray());}
public static string NotifyPos(){return Pos(FindWindowEx(Tray(),IntPtr.Zero,"TrayNotifyWnd",null));}
public static string Dpi(){return GetDpiForWindow(Tray())+" monitor "+MonitorFromWindow(Tray(),0);}
public static string Admin(){int p,v,r;IntPtr t;GetWindowThreadProcessId(Tray(),out p);OpenProcessToken(System.Diagnostics.Process.GetProcessById(p).Handle,8,out t);GetTokenInformation(t,20,out v,4,out r);return v==1?"sim":"nao";}
public static string Answers(){IntPtr r;var w=System.Diagnostics.Stopwatch.StartNew();bool ok=SendMessageTimeout(Tray(),0,IntPtr.Zero,IntPtr.Zero,2,1000,out r)!=IntPtr.Zero;return ok&&w.ElapsedMilliseconds<200?"na hora":"demora "+w.ElapsedMilliseconds+" ms";}
}
'@
[void][Q]::SetProcessDPIAware()
"botoes com progresso (ITaskbarList): $([Q]::Init())"
"posicao da barra: $([Q]::Bar(5,0))"
"estado, ocultar sozinha: $([Q]::Bar(4,0))"
"barra oculta em cada borda: $((0..3 | % {[Q]::Bar(7,$_)}) -join ' ')"
"janela da barra: $([Q]::TrayPos())"
"area de notificacao: $([Q]::NotifyPos())"
"escala: $([Q]::Dpi())"
"dona com poder de administrador: $([Q]::Admin())"
"responde: $([Q]::Answers())"
$n=New-Object Windows.Forms.NotifyIcon; $n.Icon=[Drawing.SystemIcons]::Information; $n.Text='Conferencia da Isle Bar'; $n.Visible=$true
$f=(Get-Date).AddSeconds(1.2); while((Get-Date) -lt $f){[Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 20}
$t=$n.GetType(); $b='NonPublic,Instance'; $w=$t.GetField('window',$b).GetValue($n); $id=$t.GetField('id',$b).GetValue($n)
"lugar de um icone: $([Q]::Rect($w.Handle,$id))"
$n.Dispose()
