package pl.venbu.universal;

import java.lang.instrument.Instrumentation;
import java.lang.management.GarbageCollectorMXBean;
import java.lang.management.ManagementFactory;
import java.lang.management.MemoryUsage;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;

/** Java 8+ diagnostics only. No class transformations, game hooks, or network activity. */
public final class UniversalAgent {
 private UniversalAgent(){}
 public static void premain(String args, Instrumentation unused){
  try{
   final List<GarbageCollectorMXBean> collectors=ManagementFactory.getGarbageCollectorMXBeans();
   final ScheduledExecutorService worker=Executors.newSingleThreadScheduledExecutor(r->{Thread t=new Thread(r,"Venbu-Universal");t.setDaemon(true);return t;});
   final long[] last={gc(collectors),System.nanoTime()};
   emit(0,0);
   worker.scheduleWithFixedDelay(()->{
    try{
     long now=System.nanoTime(),gc=gc(collectors);
     long elapsed=Math.max(0,(now-last[1])/1000000L);
     long delta=Math.max(0,gc-last[0]);last[0]=gc;last[1]=now;
     emit(elapsed,delta);
    }catch(RuntimeException ignored){}
   },20,20,TimeUnit.SECONDS);
  }catch(RuntimeException ignored){System.out.println("VENBU_UNIVERSAL unavailable");}
 }
 private static long gc(List<GarbageCollectorMXBean> collectors){
  long total=0;for(GarbageCollectorMXBean bean:collectors){long n=bean.getCollectionTime();if(n>0)total+=n;}return total;
 }
 private static void emit(long elapsed,long gc){
  MemoryUsage heap=ManagementFactory.getMemoryMXBean().getHeapMemoryUsage();
  System.out.printf(Locale.ROOT,"VENBU_UNIVERSAL heap_mib=%d max_mib=%d gc_ms=%d window_ms=%d%n",heap.getUsed()/1048576L,heap.getMax()<0?-1:heap.getMax()/1048576L,gc,elapsed);
 }
}
