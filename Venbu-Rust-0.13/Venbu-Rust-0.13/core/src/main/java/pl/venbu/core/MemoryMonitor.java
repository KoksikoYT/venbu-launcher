package pl.venbu.core;
import java.lang.management.ManagementFactory;
public final class MemoryMonitor {
 private final java.util.List<java.lang.management.GarbageCollectorMXBean> collectors=ManagementFactory.getGarbageCollectorMXBeans();
 private long previous=-1;
 public long gcMillis(){long total=0;for(var gc:collectors){long t=gc.getCollectionTime();if(t>=0)total+=t;}long delta=previous<0?0:Math.max(0,total-previous);previous=total;return delta;}
}
