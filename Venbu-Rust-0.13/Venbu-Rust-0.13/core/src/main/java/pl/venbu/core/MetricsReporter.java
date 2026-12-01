package pl.venbu.core;

import java.util.Locale;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicLong;

/** Bounded background logging; rendering never waits for stdout or formatting. */
public final class MetricsReporter {
 private final AtomicLong dropped=new AtomicLong();
 private final ThreadPoolExecutor worker=new ThreadPoolExecutor(1,1,30,TimeUnit.SECONDS,
   new ArrayBlockingQueue<>(8),r->{Thread t=new Thread(r,"Venbu-Metrics");t.setDaemon(true);return t;},
   (task,executor)->dropped.incrementAndGet());
 public MetricsReporter(){worker.allowCoreThreadTimeOut(true);}
 public record Sample(double fps,double p95,double low,double low01,long heap,long gc,boolean pressure,int gcPressure,
   int target,int level,long frames,long nanos,int retained,long elapsed,int mask,int rejected,int trial,long stutters,double maxFrame,
   boolean alternateRenderer,double renderWallMs,int learned,double renderCpuMs,double cpuRatio,long profileSamples,long uploadJobs,long uploadDeferrals,long uploadNs){}
 public void publish(Sample s){
  worker.execute(()->System.out.printf(Locale.ROOT,
    "VENBU_METRICS fps=%.1f p95_ms=%.2f low1_fps=%.1f low01_fps=%.1f heap_mib=%d gc_ms=%d memory_pressure=%b gc_pressure=%d target=%d level=%d frames=%d window_ns=%d retained=%d gc_window_ms=%d modules=%d rejected=%d trial=%d stutters=%d max_frame_ms=%.2f alternate_renderer=%b render_wall_ms=%.3f learned=%d render_cpu_ms=%.3f render_cpu_ratio=%.3f profile_samples=%d upload_jobs=%d upload_deferrals=%d upload_ns=%d dropped=%d%n",
    s.fps(),s.p95(),s.low(),s.low01(),s.heap(),s.gc(),s.pressure(),s.gcPressure(),s.target(),s.level(),s.frames(),s.nanos(),s.retained(),s.elapsed(),s.mask(),s.rejected(),s.trial(),s.stutters(),s.maxFrame(),s.alternateRenderer(),s.renderWallMs(),s.learned(),s.renderCpuMs(),s.cpuRatio(),s.profileSamples(),s.uploadJobs(),s.uploadDeferrals(),s.uploadNs(),dropped.getAndSet(0)));
 }
}
