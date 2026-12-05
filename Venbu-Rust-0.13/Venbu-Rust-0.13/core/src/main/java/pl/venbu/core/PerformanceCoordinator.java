package pl.venbu.core;

/** Conservative estimates from local measured windows, never OS scheduling or gameplay changes. */
public final class PerformanceCoordinator {
 public static final int UNKNOWN=0,CPU=1,GPU=2,MEMORY=3,FRAME_PACING=4;
 private int candidate,streak,kind,windows,invalidWindows;
 private int lastTarget;
 private double smoothP95,smoothFps;
 public int kind(){return kind;}

 public double p95(){return smoothP95;}
 public int update(double fps,double p95,double cpu,double gpuMs,double stutters,long gcMs,long elapsedMs,long used,long max,int target){
  if(!Double.isFinite(fps)||!Double.isFinite(p95)||fps<=0||p95<=0||target<=0){if(++invalidWindows>=3)reset();return kind;}
  if(lastTarget!=0&&lastTarget!=target)reset();lastTarget=target;invalidWindows=0;
  double budget=1000.0/target;
  if(windows==0){windows=1;smoothFps=fps;smoothP95=p95;}else{smoothFps+=.25*(fps-smoothFps);smoothP95+=.25*(p95-smoothP95);}
  int next=UNKNOWN;
  boolean pressure=smoothFps<target*.95||smoothP95>budget*1.25;
  if(pressure){
   boolean cpuKnown=Double.isFinite(cpu)&&cpu>=0&&cpu<=100;
   boolean gpuKnown=Double.isFinite(gpuMs)&&gpuMs>0&&gpuMs<=2000;
   if(max>0&&used>=0&&used<=max&&used/(double)max>=.80&&elapsedMs>0&&gcMs>=0&&gcMs<=elapsedMs&&gcMs>=elapsedMs*.05)next=MEMORY;
   else if(gpuKnown&&gpuMs>=budget*.85&&cpuKnown&&cpu<75)next=GPU;
   else if(cpuKnown&&cpu>=85&&gpuKnown&&gpuMs<budget*.70)next=CPU;
   else if(Double.isFinite(stutters)&&stutters>=.02&&stutters<=1)next=FRAME_PACING;
  }
  if(candidate!=next){candidate=next;streak=1;}else if(streak<3)streak++;
  if(streak>=(candidate==UNKNOWN?3:2))kind=candidate;
  return kind;
 }
 /** Reorder measured trials without forbidding fallback or overriding visual preferences. */
 public int priorityMask(boolean alternateRenderer){
  return switch(kind){
   case CPU -> ModulePolicy.ENTITIES|ModulePolicy.PARTICLES;
   case GPU -> ModulePolicy.PARTICLES|ModulePolicy.SHADOWS;
   case FRAME_PACING -> alternateRenderer?ModulePolicy.PARTICLES:ModulePolicy.CHUNKS;
   default -> 0;
  };
 }
 public void reset(){candidate=streak=kind=windows=invalidWindows=lastTarget=0;smoothP95=smoothFps=0;}
}
