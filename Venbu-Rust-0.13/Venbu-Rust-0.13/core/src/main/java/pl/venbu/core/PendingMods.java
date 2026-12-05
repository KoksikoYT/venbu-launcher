package pl.venbu.core;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.attribute.BasicFileAttributes;
import java.util.*;
import java.io.IOException;
/** Persist desired next-launch state only. Never rename an active JAR in the JVM. */
public final class PendingMods {
 public record Entry(String name,boolean enabled,long size,long mtime){}
 private record Change(boolean enabled,long size,long mtime){}
 private final Path dir,queue;
 private final Map<String,Change> changes=new TreeMap<>();
 public PendingMods(Path dir)throws IOException{
  this.dir=dir;this.queue=dir.resolve("venbu-pending-mods.txt");
  if(Files.exists(queue,LinkOption.NOFOLLOW_LINKS)){
   if(!Files.isRegularFile(queue,LinkOption.NOFOLLOW_LINKS)||Files.size(queue)>65536)throw new IOException("Invalid queue");
   List<String> lines=Files.readAllLines(queue,StandardCharsets.UTF_8);
   if(lines.isEmpty()||!lines.get(0).equals("VENBU_MOD_QUEUE_1")||lines.size()>257)throw new IOException("Invalid queue");
   for(String line:lines.subList(1,lines.size())){String[] a=line.split("\\t",-1);
    if(a.length!=4||!valid(a[1])||!(a[0].equals("0")||a[0].equals("1"))||changes.put(a[1],new Change(a[0].equals("1"),Long.parseLong(a[2]),Long.parseLong(a[3])))!=null)throw new IOException("Invalid queued mod");
   }
  }
 }
 private static boolean valid(String name){return !name.equals(".")&&!name.equals("..")&&!name.isEmpty()&&name.length()<=240&&name.chars().noneMatch(c->c<32||"/\\:*?\"<>|".indexOf(c)>=0)&&!name.endsWith(".")&&!name.endsWith(" ");}
 private static boolean active(String n){return n.toLowerCase(Locale.ROOT).endsWith(".jar");}
 private static boolean disabled(String n){String l=n.toLowerCase(Locale.ROOT);return List.of(".jar.disabled",".jar.off",".jar.disable",".jar.inactive").stream().anyMatch(l::endsWith);}
 public List<Entry> list()throws IOException{
  Path mods=dir.resolve("mods");if(!Files.isDirectory(mods,LinkOption.NOFOLLOW_LINKS))return List.of();
  List<Entry> out=new ArrayList<>();
  try(var stream=Files.list(mods)){for(Path p:stream.toList()){
   String n=p.getFileName().toString();if(!valid(n)||(!active(n)&&!disabled(n)))continue;
   var a=Files.readAttributes(p,BasicFileAttributes.class,LinkOption.NOFOLLOW_LINKS);if(a.isRegularFile()&&!a.isSymbolicLink())out.add(new Entry(n,active(n),a.size(),a.lastModifiedTime().toMillis()));
  }}
  out.sort(Comparator.comparing(Entry::name,String.CASE_INSENSITIVE_ORDER));return List.copyOf(out);
 }
 public boolean desired(Entry e){Change c=changes.get(e.name());return c==null?e.enabled():c.enabled();}
 public int count(){return changes.size();}
 public boolean protectedFile(Entry e){String l=e.name().toLowerCase(Locale.ROOT);return l.startsWith("venbu-core-")||l.startsWith("venbu-fps-");}
 public void toggle(Entry e)throws IOException{
  if(protectedFile(e))throw new IOException("Managed by Venbu");
  var current=Files.readAttributes(dir.resolve("mods").resolve(e.name()),BasicFileAttributes.class,LinkOption.NOFOLLOW_LINKS);
  if(!current.isRegularFile()||current.size()!=e.size()||current.lastModifiedTime().toMillis()!=e.mtime())throw new IOException("JAR changed on disk");
  var old=new TreeMap<>(changes);boolean want=!desired(e);
  if(want==e.enabled())changes.remove(e.name());else changes.put(e.name(),new Change(want,e.size(),e.mtime()));
  try{save();}catch(IOException ex){changes.clear();changes.putAll(old);throw ex;}
 }
 private void save()throws IOException{
  if(changes.size()>256)throw new IOException("Too many changes");
  if(Files.exists(queue,LinkOption.NOFOLLOW_LINKS)&&!Files.isRegularFile(queue,LinkOption.NOFOLLOW_LINKS))throw new IOException("Invalid queue path");
  StringBuilder b=new StringBuilder("VENBU_MOD_QUEUE_1\n");
  for(var e:changes.entrySet()){var c=e.getValue();b.append(c.enabled()?"1":"0").append('\t').append(e.getKey()).append('\t').append(c.size()).append('\t').append(c.mtime()).append('\n');}
  byte[] bytes=b.toString().getBytes(StandardCharsets.UTF_8);if(bytes.length>65536)throw new IOException("Queue too large");
  Path temp=Files.createTempFile(dir,".venbu-mod-queue-",".tmp");
  try{Files.write(temp,bytes);Files.move(temp,queue,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);}finally{Files.deleteIfExists(temp);}
 }
}
