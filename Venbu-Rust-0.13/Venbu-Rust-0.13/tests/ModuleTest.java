import pl.venbu.core.ModulePolicy;
public class ModuleTest {
 public static void main(String[] args){
  var p=new ModulePolicy(ModulePolicy.ALL&~ModulePolicy.CHUNKS);
  int m=p.update(2,0,100,15);
  if(m!=1||p.trial()!=1)throw new AssertionError("first trial");
  if(p.update(2,m,100,15)!=1)throw new AssertionError("settle");
  if(p.update(2,m,100,15)!=0||p.rejected()!=1)throw new AssertionError("rollback");
  m=p.update(2,0,100,15);if(m!=2)throw new AssertionError("independent next");
  p.update(2,m,110,14);if(p.update(2,m,110,14)!=2||p.trial()!=0)throw new AssertionError("accept");
  m=p.update(2,2,110,14);if(m!=10||p.trial()!=8)throw new AssertionError("skip chunks");
  if(p.update(2,2,110,14)!=2||p.rejected()!=9)throw new AssertionError("user override");
  if(p.update(0,2,180,5)!=0||p.rejected()!=0)throw new AssertionError("restore");
  if(new ModulePolicy(0).update(2,0,100,15)!=0)throw new AssertionError("safe mode");
  System.out.println("Module PASS");
 }
}
