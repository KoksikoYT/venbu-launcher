import pl.venbu.core.AdaptiveGuard;
public class GuardTest {
 public static void main(String[] args){
  var g=new AdaptiveGuard();
  if(g.update(1,100,15)!=1||!g.evaluating())throw new AssertionError("start trial");
  if(g.update(2,100,15)!=1)throw new AssertionError("settling");
  if(g.update(2,101,15)!=0||!g.coolingDown())throw new AssertionError("rollback");
  for(int i=0;i<10;i++)if(g.update(2,100,15)!=0)throw new AssertionError("cooldown");
  if(g.update(2,100,15)!=1)throw new AssertionError("retry");
  g.update(2,110,14);
  if(g.update(2,110,14)!=1||g.evaluating())throw new AssertionError("keep effective");
  if(g.update(2,110,14)!=2)throw new AssertionError("next level");
  if(g.update(0,180,5)!=0||g.evaluating())throw new AssertionError("restore");
  g.reset();if(g.level()!=0||g.coolingDown())throw new AssertionError("reset");
  if(g.update(2,Double.NaN,5)!=0)throw new AssertionError("invalid input");
  System.out.println("Guard PASS");
 }
}
