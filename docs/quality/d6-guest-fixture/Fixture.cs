using System;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Net.NetworkInformation;
using System.Net.Security;
using System.Management;
using System.Security.Authentication;
using System.Security.Principal;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Threading;
using System.Collections.Generic;

// D6 guest-only disposable loopback fixture. Never use as a production service.
class Fixture {
 const string Domain="updates.d6.test", Root="D:\\", Volume="HD_D6_LAB";
 const string OldExe="HealthDesk Updater Candidate_0.1.0_x64-setup.exe", NewExe="HealthDesk Updater Candidate_0.1.1_x64-setup.exe";
 static volatile string mode="old";
 static volatile bool stopping=false;
 static TcpListener listener;
 static X509Certificate2 certificate;
 const string Marker="127.0.0.1 updates.d6.test # HEALTHDESK-D6-DISPOSABLE-VM";
 static readonly string[] Media = {
  "94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b  v0.1.0/Cargo.updater-candidate.lock",
  "c27625a6b7b8db8264bb2bdd3e4afed6790c70979ffc92a59505c0df59122792  v0.1.0/D6-media-evidence.json",
  "374395cbcff3c8577d2fb858d49f2a461819985a4fa39b2c2e9ae2dfc26d2a47  v0.1.0/"+OldExe,
  "e72aaee4711815f1c6d6e6bf4aed45102eb8c4ca37e160ffcb2085a6dd068a3b  v0.1.0/"+OldExe+".sig",
  "1ca1863dd0f95ce1c94fe1220c0122332b35a6cf7104f9a920eb0c1e0c8acabd  v0.1.0/latest.json",
  "94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b  v0.1.1/Cargo.updater-candidate.lock",
  "4b2c783f6b51d20c18fd1e765025213abe12a6c52d4ce49788de2253f40c35e5  v0.1.1/D6-media-evidence.json",
  "039a6060349a2ac30b7ae8616dd0f41d66055700762d18567f2b16d2073d2485  v0.1.1/"+NewExe,
  "046098ae3fd2774115cf5b48482af38731c3af7c381a81c3f9e7573e8b8080a0  v0.1.1/"+NewExe+".sig",
  "1ab8fb6944a3a4d5f58edda48bca12949b0d85f1578df4289c938a13ac416c0a  v0.1.1/latest.json",
  "d5d3a4ce3c5f5b924692f8272954d5f31b20140d77d858e16bd25526b3d7e52d  candidate-public-key.pub",
  "a2fae02875b20de0c10eab8495f2ef026e4a381c0592a5d11dba03cc59af2fdf  README.txt"
 };
 public static bool GuestAllowed(string manufacturer,string model,bool x64,bool networking,bool media) {
  return manufacturer=="Microsoft Corporation" && model=="Virtual Machine" && x64 && !networking && media;
 }
 public static string Pick(string m,string verb,string host,string route) {
  if((verb!="GET" && verb!="HEAD") || !(host==Domain || host==Domain+":443"))return null;
  if(m!="old"&&m!="new"&&m!="tamper"&&m!="none"&&m!="slow")return null;
  if(route=="/latest.json")return m=="none"?"204":(m=="old"?"v0.1.0/latest.json":"v0.1.1/latest.json");
  if(m=="old" && route=="/"+OldExe.Replace(" ","%20"))return "v0.1.0/"+OldExe;
  if((m=="new"||m=="tamper"||m=="slow") && route=="/"+NewExe.Replace(" ","%20"))return "v0.1.1/"+NewExe;
  return null;
 }
 static bool IsIsolated() {
  return !NetworkInterface.GetAllNetworkInterfaces().Any(n=>n.NetworkInterfaceType!=NetworkInterfaceType.Loopback && n.OperationalStatus==OperationalStatus.Up);
 }
 static void Guard() {
  if(!String.Equals(Path.GetPathRoot(System.Reflection.Assembly.GetExecutingAssembly().Location),Root,StringComparison.OrdinalIgnoreCase))throw new Exception("Run only from dedicated mounted D: lab DVD");
  var ds=DriveInfo.GetDrives();
  bool media=ds.Length==2 && ds.Any(d=>d.Name=="C:\\"&&d.DriveType==DriveType.Fixed) &&
    ds.Any(d=>d.Name==Root&&d.DriveType==DriveType.CDRom&&d.IsReady&&d.VolumeLabel==Volume);
  string manufacturer="",model="";
  using(var q=new ManagementObjectSearcher("SELECT Manufacturer, Model FROM Win32_ComputerSystem"))
   foreach(ManagementObject x in q.Get()){manufacturer=(string)x["Manufacturer"];model=(string)x["Model"];}
  if(!GuestAllowed(manufacturer,model,Environment.Is64BitOperatingSystem&&!IsArm(),!IsIsolated(),media))throw new Exception("Dedicated disconnected Hyper-V x64 guest and exact readonly D: media required");
 }
 static bool IsArm(){return Environment.GetEnvironmentVariable("PROCESSOR_ARCHITECTURE")!="AMD64";}
 static string Hash(string path){using(var f=File.OpenRead(path))using(var h=SHA256.Create())return BitConverter.ToString(h.ComputeHash(f)).Replace("-","").ToLowerInvariant();}
 static void VerifyMedia(){
  foreach(var line in Media){
   string expected=line.Substring(0,64),path=Path.Combine(Root,line.Substring(66).Replace('/','\\'));
   if(Hash(path)!=expected)throw new Exception("Media mismatch: "+line.Substring(66));
  }
  Console.WriteLine("Fixture media "+Media.Length+"/"+Media.Length+" verified");
 }
 static byte[] AppendMapping(byte[] original) {
  string raw=Encoding.UTF8.GetString(original);
  foreach(string line in raw.Split('\n')){
   string active=line.Split('#')[0].Trim();
   if(active.Split((char[])null,StringSplitOptions.RemoveEmptyEntries).Any(x=>String.Equals(x,Domain,StringComparison.OrdinalIgnoreCase)))throw new Exception("Existing mapping: refuse to modify");
  }
  return original.Concat(Encoding.ASCII.GetBytes("\r\n"+Marker+"\r\n")).ToArray();
 }
 static void Send(SslStream ssl,int code,string type,Stream file,bool head,bool tamper,bool slow) {
  string reason=code==200?"OK":code==204?"No Content":code==404?"Not Found":"Bad Request";
  long length=file==null?0:file.Length;
  byte[] hdr=Encoding.ASCII.GetBytes("HTTP/1.1 "+code+" "+reason+"\r\nContent-Length: "+length+"\r\nContent-Type: "+type+"\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n");
  ssl.Write(hdr,0,hdr.Length);
  if(file!=null&&!head){
   byte[] b=new byte[64*1024];int n;bool first=true;
   while((n=file.Read(b,0,b.Length))>0){ if(!IsIsolated()||stopping)throw new IOException("Isolation/stop");if(tamper&&first)b[0]^=1;first=false;ssl.Write(b,0,n);if(slow)Thread.Sleep(40); }
  }
  ssl.Flush();
 }
 static void Serve(TcpClient client) {
  using(client)try{
   if(!IsIsolated()||!IPAddress.IsLoopback(((IPEndPoint)client.Client.RemoteEndPoint).Address))return;
   client.ReceiveTimeout=5000;client.SendTimeout=10000;
   using(var s=new SslStream(client.GetStream(),false)){
    s.AuthenticateAsServer(certificate,false,SslProtocols.Tls12,false);
    // Read a bounded, ASCII-only HTTP/1 request header; no request body or forwarding.
    var bytes=new List<byte>();int next;
    while(bytes.Count<8192&&(next=s.ReadByte())>=0){
     if(next>127 || (next<32&&next!=13&&next!=10&&next!=9))return;
     bytes.Add((byte)next);int len=bytes.Count;
     if(len>=4&&bytes[len-4]==13&&bytes[len-3]==10&&bytes[len-2]==13&&bytes[len-1]==10)break;
    }
    string raw=Encoding.ASCII.GetString(bytes.ToArray());
    if(!raw.EndsWith("\r\n\r\n"))return;
    string[] lines=raw.Split(new[]{"\r\n"},StringSplitOptions.None), request=lines[0].Split(' ');
    if(request.Length!=3||request[2]!="HTTP/1.1"){Send(s,400,"text/plain",null,false,false,false);return;}
    string host=null;
    foreach(string line in lines.Skip(1)){
     if(line.StartsWith("Host:",StringComparison.OrdinalIgnoreCase)){if(host!=null)return;host=line.Substring(5).Trim();}
     if(line.StartsWith("Transfer-Encoding:",StringComparison.OrdinalIgnoreCase)||(line.StartsWith("Content-Length:",StringComparison.OrdinalIgnoreCase)&&line.Substring(15).Trim()!="0")||line.StartsWith("Authorization:",StringComparison.OrdinalIgnoreCase)||line.StartsWith("Cookie:",StringComparison.OrdinalIgnoreCase))return;
    }
    string m=mode,route=Pick(m,request[0],host,request[1]);
    if(route==null){Send(s,404,"text/plain",null,false,false,false);Console.WriteLine("REJECT 404");return;}
    if(route=="204"){Send(s,204,"text/plain",null,false,false,false);Console.WriteLine("NO_UPDATE 204");return;}
    bool exe=route.EndsWith(".exe",StringComparison.Ordinal);
    using(var f=File.OpenRead(Path.Combine(Root,route.Replace('/','\\'))))Send(s,200,exe?"application/octet-stream":"application/json",f,request[0]=="HEAD",m=="tamper"&&exe,m=="slow"&&exe);
    Console.WriteLine("FIXTURE "+m+" "+(exe?"package":"manifest")+" 200");
   }
  } catch(Exception){Console.WriteLine("FIXTURE connection ended");}
 }
 static void RunServer(){
  try{while(!stopping){var c=listener.AcceptTcpClient();Serve(c);}}
  catch(SocketException){if(!stopping)Console.WriteLine("Listener stopped; exit with quit");}
 }
 public static int Main(string[] args){
  if(args.Length!=0){Console.WriteLine("No arguments accepted.");return 2;}
  string hosts=null,backup=null,expected=null;byte[] original=null,modified=null;bool changed=false,trust=false; CngKey serverKey=null;
  try{
   Guard();VerifyMedia();
   if(!new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator))throw new Exception("Guest administrator approval required; no changes made");
   Console.WriteLine("D6 isolated guest only. Exact short-lived TLS trust + fixed hosts mapping. Type D6 LAB to confirm.");
   if(Console.ReadLine()!="D6 LAB")return 2;
   Guard();
   hosts=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System),"drivers\\etc\\hosts");
   string evidence=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"HealthDesk-D6-Disposable-Fixture");
   if(Directory.Exists(evidence)||File.Exists(evidence))throw new Exception("Existing rollback evidence: inspect before retry");
   original=File.ReadAllBytes(hosts);modified=AppendMapping(original);
   Directory.CreateDirectory(evidence);
   backup=Path.Combine(evidence,"hosts.original");File.WriteAllBytes(backup,original);
   expected=Path.Combine(evidence,"hosts.expected");File.WriteAllBytes(expected,modified);
   if(!File.ReadAllBytes(hosts).SequenceEqual(original))throw new Exception("hosts changed during preparation");
   // The following identity is a temporary exact-host leaf, not a CA or production identity.
   // Schannel needs a provider-backed key. This unique CurrentUser CNG key is
   // non-exportable, never written as a PFX, and deleted by exact handle in finally.
   string keyName="HealthDesk-D6-Disposable-"+Guid.NewGuid().ToString("N");
   File.WriteAllText(Path.Combine(evidence,"test-key-name.txt"),keyName);
   var keyParams=new CngKeyCreationParameters();
   keyParams.Provider=CngProvider.MicrosoftSoftwareKeyStorageProvider;
   keyParams.ExportPolicy=CngExportPolicies.None;
   keyParams.KeyUsage=CngKeyUsages.Signing|CngKeyUsages.Decryption;
   keyParams.Parameters.Add(new CngProperty("Length",BitConverter.GetBytes(2048),CngPropertyOptions.None));
   serverKey=CngKey.Create(CngAlgorithm.Rsa,keyName,keyParams);
   using(var rsa=new RSACng(serverKey)){
    var req=new CertificateRequest("CN="+Domain,rsa,HashAlgorithmName.SHA256,RSASignaturePadding.Pkcs1);
    var san=new SubjectAlternativeNameBuilder();san.AddDnsName(Domain);req.CertificateExtensions.Add(san.Build());
    req.CertificateExtensions.Add(new X509BasicConstraintsExtension(false,false,0,true));
    req.CertificateExtensions.Add(new X509KeyUsageExtension(X509KeyUsageFlags.DigitalSignature|X509KeyUsageFlags.KeyEncipherment,true));
    var eku=new OidCollection();eku.Add(new Oid("1.3.6.1.5.5.7.3.1"));req.CertificateExtensions.Add(new X509EnhancedKeyUsageExtension(eku,true));
    certificate=req.CreateSelfSigned(DateTimeOffset.Now.AddMinutes(-2),DateTimeOffset.Now.AddHours(2));
   }
   if(!certificate.HasPrivateKey)throw new Exception("Named test server key not attached");
   byte[] publicDer=certificate.Export(X509ContentType.Cert);
   File.WriteAllBytes(Path.Combine(evidence,"test-leaf.cer"),publicDer);
   File.WriteAllText(Path.Combine(evidence,"test-leaf.thumbprint.txt"),certificate.Thumbprint);
   Guard();
   using(var publicCert=new X509Certificate2(publicDer))using(var root=new X509Store(StoreName.Root,StoreLocation.CurrentUser)){
    root.Open(OpenFlags.ReadWrite);
    if(root.Certificates.Find(X509FindType.FindByThumbprint,certificate.Thumbprint,false).Count!=0)throw new Exception("Unexpected existing test trust");
    root.Add(publicCert);trust=true;
   }
   changed=true;File.WriteAllBytes(hosts,modified);
   if(!File.ReadAllBytes(hosts).SequenceEqual(modified))throw new Exception("hosts write did not match");
   var answers=Dns.GetHostAddresses(Domain);if(answers.Length!=1||!answers[0].Equals(IPAddress.Loopback))throw new Exception("Resolution not loopback");
   Guard();listener=new TcpListener(IPAddress.Loopback,443);listener.Start(2);
   var thread=new Thread(RunServer);thread.IsBackground=true;thread.Start();
   Console.WriteLine("READY: HTTPS loopback only; mode=old");
   Console.WriteLine("Commands: old | none | new | slow | tamper | quit");
   string command;
   while((command=Console.ReadLine())!=null&&command!="quit"){
    if(command=="old"||command=="none"||command=="new"||command=="slow"||command=="tamper"){mode=command;Console.WriteLine("MODE "+mode);}
    else Console.WriteLine("Unknown command; no action");
   }
   return 0;
  }catch(Exception e){Console.WriteLine("STOP: "+e.Message);return 1;}
  finally{
   stopping=true;if(listener!=null)listener.Stop();
   if(changed){try{if(File.ReadAllBytes(hosts).SequenceEqual(modified)){File.WriteAllBytes(hosts,original);Console.WriteLine("HOSTS RESTORED "+File.ReadAllBytes(hosts).SequenceEqual(original));}else Console.WriteLine("HOSTS CONFLICT: retain evidence and revert checkpoint");}catch{Console.WriteLine("HOSTS cleanup failed: revert checkpoint");}}
   if(trust&&certificate!=null)try{using(var root=new X509Store(StoreName.Root,StoreLocation.CurrentUser)){root.Open(OpenFlags.ReadWrite);foreach(var c in root.Certificates.Find(X509FindType.FindByThumbprint,certificate.Thumbprint,false)){if(c.RawData.SequenceEqual(certificate.RawData))root.Remove(c);}Console.WriteLine("TEST TRUST REMAINING "+root.Certificates.Find(X509FindType.FindByThumbprint,certificate.Thumbprint,false).Count);}}catch{Console.WriteLine("Trust cleanup failed: revert checkpoint");}
   if(certificate!=null)certificate.Dispose(); if(serverKey!=null)try{serverKey.Delete();Console.WriteLine("TEST SERVER KEY DELETED");}catch{Console.WriteLine("TEST SERVER KEY cleanup failed: revert checkpoint");}finally{serverKey.Dispose();}
   if(backup!=null)Console.WriteLine("Rollback evidence retained in dedicated guest LocalAppData; revert initial checkpoint after testing.");
  }
 }
}

