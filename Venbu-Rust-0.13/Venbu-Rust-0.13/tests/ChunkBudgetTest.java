import pl.venbu.core.ChunkUploadBudget;
public class ChunkBudgetTest{
 public static void main(String[] args)throws Exception{
  if(!ChunkUploadBudget.permits())throw new AssertionError("outside render");
  ChunkUploadBudget.enter(360,30);
  for(int i=0;i<2;i++){if(!ChunkUploadBudget.permits())throw new AssertionError("minimum progress");ChunkUploadBudget.served();}
  Thread.sleep(5);
  if(ChunkUploadBudget.permits())throw new AssertionError("budget");
  ChunkUploadBudget.exit();if(!ChunkUploadBudget.permits())throw new AssertionError("cleanup");
  for(int i=0;i<28;i++){ChunkUploadBudget.enter(360,30);ChunkUploadBudget.exit();}
  ChunkUploadBudget.enter(360,30);
  for(int i=0;i<100;i++){if(!ChunkUploadBudget.permits())throw new AssertionError("periodic drain");ChunkUploadBudget.served();}
  ChunkUploadBudget.exit();
  ChunkUploadBudget.arm(360,30);ChunkUploadBudget.beginWorldRender();
  for(int i=0;i<2;i++)ChunkUploadBudget.served();
  Thread.sleep(5);if(ChunkUploadBudget.permits())throw new AssertionError("world scope");
  ChunkUploadBudget.disarm();if(!ChunkUploadBudget.permits())throw new AssertionError("scope exit");
  var stats=ChunkUploadBudget.takeStats();if(stats.jobs()<104||stats.deferrals()<2||stats.nanos()<=0)throw new AssertionError("telemetry");
  ChunkUploadBudget.reset();if(ChunkUploadBudget.takeStats().jobs()!=0)throw new AssertionError("reset");
  System.out.println("Chunk budget PASS");
 }
}
