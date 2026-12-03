import pl.venbu.core.WorkBudget;
public class WorkBudgetTest {
 public static void main(String[] args){
  long normal=WorkBudget.nanos(120,8,0,false);
  if(WorkBudget.nanos(120,8,0,true)>=normal)throw new AssertionError("CPU pressure");
  if(WorkBudget.nanos(120,20,12,true)<=WorkBudget.nanos(120,20,0,true))throw new AssertionError("catchup");
  for(int target:new int[]{0,30,120,360,10000})for(int backlog:new int[]{-1,0,12,100}){long n=WorkBudget.nanos(target,Double.NaN,backlog,true);if(n<250000||n>3000000)throw new AssertionError("bounded");}
  System.out.println("Work budget PASS");
 }
}
