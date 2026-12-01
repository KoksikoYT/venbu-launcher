package pl.venbu.core;
import java.lang.management.ManagementFactory;
import java.lang.management.ThreadMXBean;

/** Optional sampled render-thread CPU/wall timing; never guesses GPU utilization. */
public final class RenderProfiler {
 private final ThreadMXBean bean=ManagementFactory.getThreadMXBean();
 private final boolean cpuAvailable=bean.isCurrentThreadCpuTimeSupported()&&bean.isThreadCpuTimeEnabled();
 private long wallStart,cpuStart,wallTotal,cpuTotal,samples,cpuSamples;
 private int frame;
 private boolean timing;
 public record Stats(double wallMs,double cpuMs,double cpuRatio,long samples){}
 public void begin(){
  timing=(frame++&7)==0;
  if(timing){wallStart=System.nanoTime();cpuStart=cpuAvailable?bean.getCurrentThreadCpuTime():-1;}
 }
 public void end(){
  if(!timing)return;timing=false;
  long wall=System.nanoTime()-wallStart;
  if(wall<=0||wall>2_000_000_000L)return;
  wallTotal+=wall;samples++;
  if(cpuStart>=0){long cpu=bean.getCurrentThreadCpuTime()-cpuStart;if(cpu>=0){cpuTotal+=cpu;cpuSamples++;}}
 }
 public Stats take(){
  var s=new Stats(samples==0?0:wallTotal/(1e6*samples),cpuSamples==0?0:cpuTotal/(1e6*cpuSamples),
   cpuSamples==0||wallTotal==0?-1:Math.min(1.0,(double)cpuTotal/wallTotal),samples);
  reset();return s;
 }
 public void reset(){wallTotal=cpuTotal=samples=cpuSamples=0;timing=false;}
}
