package pl.venbu.core;

/** Opt-in singleplayer FIFO admission control. No queue traversal, dropping,
 * reordering or worker changes. Bounded catch-up instead of an unlimited
 * periodic drain. Individual upload calls are not preemptible. */
public final class ChunkUploadBudget {
 private static final ThreadLocal<ChunkUploadBudget> LOCAL=ThreadLocal.withInitial(ChunkUploadBudget::new);
 private boolean active,armed,delayed;
 private int target,served,consecutiveLimited;
 private double p95;
 private long deadline;
 private ChunkUploadBudget(){}
 public static void arm(int target,double p95){var b=LOCAL.get();b.armed=true;b.target=target;b.p95=p95;}
 public static void beginWorldRender(){var b=LOCAL.get();if(b.armed&&!b.active)enter(b.target,b.p95);}
 public static void reset(){LOCAL.remove();}
 public static void disarm(){var b=LOCAL.get();b.armed=b.active=false;}
 public static void enter(int target,double p95){
  var b=LOCAL.get();b.active=true;b.served=0;b.delayed=false;
  long frame=1_000_000_000L/Math.max(10,target);
  double ratio=p95>0&&p95>frame/1e6*1.2?.10:.20;
  // Increase headroom gradually if a backlog survived successive frames.
  ratio=Math.min(.40,ratio+Math.min(12,b.consecutiveLimited)*.02);
  b.deadline=System.nanoTime()+Math.max(250_000L,Math.min(3_000_000L,(long)(frame*ratio)));
 }
 public static void exit(){
  var b=LOCAL.get();if(!b.active)return;
  b.consecutiveLimited=b.delayed?Math.min(64,b.consecutiveLimited+1):0;b.active=false;
 }
 public static boolean permits(){
  var b=LOCAL.get();if(!b.active)return true;
  int floor=b.consecutiveLimited>=12?8:b.consecutiveLimited>=4?4:2;
  boolean permit=b.served<floor||(b.served<64&&System.nanoTime()-b.deadline<0);
  if(!permit)b.delayed=true;
  return permit;
 }
 public static void served(){var b=LOCAL.get();if(b.active)b.served++;}
}
