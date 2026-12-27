using System;
class FixtureTests {
 static int count; static void Check(bool ok){if(!ok)throw new Exception("fixture self-test failure #"+(count+1));count++;}
 public static int Main(){
  Check(Fixture.Pick("old","GET","updates.d6.test","/latest.json")=="v0.1.0/latest.json");
  Check(Fixture.Pick("new","HEAD","updates.d6.test:443","/latest.json")=="v0.1.1/latest.json");
  Check(Fixture.Pick("none","GET","updates.d6.test","/latest.json")=="204");
  Check(Fixture.Pick("new","GET","updates.d6.test","/HealthDesk%20Updater%20Candidate_0.1.1_x64-setup.exe")=="v0.1.1/HealthDesk Updater Candidate_0.1.1_x64-setup.exe");
  Check(Fixture.Pick("old","GET","updates.d6.test","/HealthDesk%20Updater%20Candidate_0.1.1_x64-setup.exe")==null);
  Check(Fixture.Pick("new","POST","updates.d6.test","/latest.json")==null);
  Check(Fixture.Pick("new","GET","other.test","/latest.json")==null);
  Check(Fixture.Pick("new","GET","updates.d6.test","/../latest.json")==null);
  Check(Fixture.Pick("new","GET","updates.d6.test","/latest.json?x=1")==null);
  Check(Fixture.Pick("new","GET","updates.d6.test","https://updates.d6.test/latest.json")==null);
  Check(Fixture.Pick("bogus","GET","updates.d6.test","/latest.json")==null);
  Check(Fixture.GuestAllowed("Microsoft Corporation","Virtual Machine",true,false,true));
  Check(!Fixture.GuestAllowed("Microsoft Corporation","Virtual Machine",true,true,true));
  Check(!Fixture.GuestAllowed("Microsoft Corporation","Virtual Machine",true,false,false));
  Check(!Fixture.GuestAllowed("Other","Virtual Machine",true,false,true));
  Check(!Fixture.GuestAllowed("Microsoft Corporation","Virtual Machine",false,false,true));
  Console.WriteLine("PURE SELF-TEST "+count+"/"+count+" PASS; no I/O or system settings changed");return 0;
 }
}
