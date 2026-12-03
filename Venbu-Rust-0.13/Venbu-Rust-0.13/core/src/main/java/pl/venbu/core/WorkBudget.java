package pl.venbu.core;

/** Bounded budget for existing FIFO work; does not change task order or OS scheduling. */
public final class WorkBudget {
 public static long nanos(int target,double p95,int backlog,boolean cpuPressure){
  long frame=1_000_000_000L/Math.max(10,target);
  double ratio=Double.isFinite(p95)&&p95>frame/1e6*1.2?.10:.20;
  if(cpuPressure)ratio*=.8;
  ratio=Math.min(.40,ratio+Math.max(0,Math.min(12,backlog))*.02);
  return Math.max(250_000L,Math.min(3_000_000L,(long)(frame*ratio)));
 }
 private WorkBudget(){}
}
