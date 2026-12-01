package pl.venbu.core;

/** Experimental FIFO upload budget, scoped to the current singleplayer render.
 *  Never delays outside that scope, never removes an unexecuted job, and
 *  periodically permits the original full drain. No worker/simulation changes. */
public final class ChunkUploadBudget {
 private static final ThreadLocal<ChunkUploadBudget> LOCAL=ThreadLocal.withInitial(ChunkUploadBudget::new);
 private boolean active,armed;
 private int target;
 private double p95;
 private int served,frames;
 private long deadline;
 private ChunkUploadBudget(){}
 public static void arm(int target,double p95){var b=LOCAL.get();b.armed=true;b.target=target;b.p95=p95;}
 public static void beginWorldRender(){var b=LOCAL.get();if(b.armed)enter(b.target,b.p95);}
 public static void disarm(){var b=LOCAL.get();b.armed=b.active=false;}
 public static void enter(int target,double p95){
  var b=LOCAL.get();
  b.active=true;b.served=0;
  b.frames=(b.frames+1)%30;
  long frame=1_000_000_000L/Math.max(10,target);
  double ratio=p95>0&&p95>frame/1e6*1.2?.10:.20;
  b.deadline=System.nanoTime()+Math.max(250_000L,Math.min(2_000_000L,(long)(frame*ratio)));
 }
 public static void exit(){LOCAL.get().active=false;}
 public static boolean permits(){
  var b=LOCAL.get();
  if(!b.active||b.frames==0)return true;
  return b.served<2||(b.served<64&&System.nanoTime()-b.deadline<0);
 }
 public static void served(){var b=LOCAL.get();if(b.active)b.served++;}
}
