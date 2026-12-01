package pl.venbu.core;

/** Opt-in singleplayer FIFO budgeting. Adapt to observed upload cost and backlog.
 * No job removal without execution, no reordering, no worker-thread changes. */
public final class ChunkUploadBudget {
 private static final ThreadLocal<ChunkUploadBudget> LOCAL=ThreadLocal.withInitial(ChunkUploadBudget::new);
 private boolean active,armed,limited;
 private int target,served,frames,backlogFrames;
 private double p95,averageJobNs;
 private long budgetNs,spent,jobStart,windowJobs,windowDeferrals,windowNs;
 private ChunkUploadBudget(){}
 public record Stats(long jobs,long deferrals,long nanos){}
 public static void arm(int target,double p95){var b=LOCAL.get();b.armed=true;b.target=target;b.p95=p95;}
 public static void beginWorldRender(){var b=LOCAL.get();if(b.armed)enter(b.target,b.p95);}
 public static void disarm(){var b=LOCAL.get();finish(b);b.armed=b.active=false;}
 public static void enter(int target,double p95){
  var b=LOCAL.get();finish(b);
  b.active=true;b.served=0;b.spent=0;b.limited=false;
  b.frames=(b.frames+1)%30;
  long frame=1_000_000_000L/Math.max(10,target);
  double ratio=p95>0&&p95>frame/1e6*1.2?.10:.20;
  // Raise the bounded budget gradually under sustained queue pressure.
  b.budgetNs=Math.max(250_000L,Math.min(3_000_000L,(long)(frame*ratio)+Math.min(1_000_000L,b.backlogFrames*50_000L)));
 }
 private static void finishJob(ChunkUploadBudget b){
  if(b.jobStart==0)return;
  long dt=System.nanoTime()-b.jobStart;b.jobStart=0;
  if(dt>0&&dt<=2_000_000_000L){b.spent+=dt;b.windowNs+=dt;b.averageJobNs=b.averageJobNs==0?dt:b.averageJobNs*.875+dt*.125;}
 }
 private static void finish(ChunkUploadBudget b){
  if(!b.active)return;
  finishJob(b);
  b.backlogFrames=b.limited?Math.min(20,b.backlogFrames+1):Math.max(0,b.backlogFrames-2);
  b.active=false;
 }
 public static void exit(){finish(LOCAL.get());}
 public static boolean permits(){
  var b=LOCAL.get();if(!b.active)return true;
  finishJob(b);
  if(b.frames==0||b.served<2)return true;
  boolean ok=b.served<64&&b.spent+b.averageJobNs<b.budgetNs;
  if(!ok&&!b.limited){b.limited=true;b.windowDeferrals++;}
  return ok;
 }
 public static void served(){var b=LOCAL.get();if(b.active){b.served++;b.windowJobs++;b.jobStart=System.nanoTime();}}
 public static Stats takeStats(){var b=LOCAL.get();var s=new Stats(b.windowJobs,b.windowDeferrals,b.windowNs);b.windowJobs=b.windowDeferrals=b.windowNs=0;return s;}
 public static void reset(){LOCAL.remove();}
}
