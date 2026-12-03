import pl.venbu.core.LastLookup;
import pl.venbu.core.WorkBudget;
public class LookupTest{
 private static void check(boolean b){if(!b)throw new AssertionError();}
 public static void main(String[] args){
  var c=new LastLookup<String,Object>();var k=new String("sprite");var v=new Object();
  check(c.get(k)==null);c.put(k,v);check(c.get(k)==v);
  check(c.get(new String("sprite"))==null);c.clear();check(c.get(k)==null);
  c.put(k,v);c.put(k,null);check(c.get(k)==null);
  check(WorkBudget.nanos(120,20,0,true)<WorkBudget.nanos(120,20,0,false));
  check(WorkBudget.nanos(120,20,12,true)>=WorkBudget.nanos(120,20,0,true));
  check(WorkBudget.nanos(360,30,0,true)>=250000);
  check(WorkBudget.nanos(10,100,64,false)<=3000000);
  System.out.println("Lookup and work budget PASS");
 }
}
