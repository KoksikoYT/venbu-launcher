package pl.venbu.core;
import java.lang.management.ManagementFactory;
import java.lang.management.GarbageCollectorMXBean;
public final class MemoryMonitor {
 private final GarbageCollectorMXBean[] collectors=ManagementFactory.getGarbageCollectorMXBeans().toArray(new GarbageCollectorMXBean[0]);
 private final long[] previous=new long[collectors.length];
 public MemoryMonitor(){java.util.Arrays.fill(previous,-1);}
 public long gcMillis(){
  long delta=0;
  for(int i=0;i<collectors.length;i++){
   long t=collectors[i].getCollectionTime(),old=previous[i];
   if(t>=0&&old>=0&&t>=old)delta+=t-old;
   previous[i]=t;
  }
  return delta;
 }
}
