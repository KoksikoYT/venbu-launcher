import pl.venbu.core.PendingMods;
import java.nio.file.*;
public class PendingModsTest{
 public static void main(String[] args)throws Exception{
  Path root=Files.createTempDirectory("venbu-pending-test-");
  try{
   Path mods=Files.createDirectory(root.resolve("mods"));
   Files.writeString(mods.resolve("example.jar"),"a");Files.writeString(mods.resolve("another.jar.off"),"b");Files.writeString(mods.resolve("venbu-core-1.jar"),"c");
   var q=new PendingMods(root);var list=q.list();
   var a=list.stream().filter(e->e.name().equals("example.jar")).findFirst().orElseThrow();
   var b=list.stream().filter(e->e.name().equals("another.jar.off")).findFirst().orElseThrow();
   var c=list.stream().filter(e->e.name().startsWith("venbu-core-")).findFirst().orElseThrow();
   q.toggle(a);q.toggle(b);if(q.count()!=2||q.desired(a)||!q.desired(b)||!Files.exists(mods.resolve("example.jar"))||!Files.exists(mods.resolve("another.jar.off")))throw new AssertionError("queue mutated game files");
   var saved=new PendingMods(root);if(saved.desired(a)||!saved.desired(b))throw new AssertionError("state not persisted");
   saved.toggle(a);if(saved.count()!=1||!saved.desired(a))throw new AssertionError("cancel failed");
   try{saved.toggle(c);throw new AssertionError("managed file changed");}catch(java.io.IOException expected){}
   Files.writeString(mods.resolve("example.jar"),"longer");try{saved.toggle(a);throw new AssertionError("stale file accepted");}catch(java.io.IOException expected){}
   System.out.println("PendingMods PASS");
  }finally{try(var files=Files.walk(root)){for(Path p:files.sorted(java.util.Comparator.reverseOrder()).toList())Files.deleteIfExists(p);}}
 }
}
