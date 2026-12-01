package pl.venbu.core;

/** Conservative per-world feedback. A failed trial restores the previous quality level. */
public final class AdaptiveGuard {
 private int level,trialWindows,cooldown;
 private double baselineFps,baselineP95;
 private boolean trial;
 public int level(){return level;}
 public boolean coolingDown(){return cooldown>0;}
 public boolean evaluating(){return trial;}
 public int update(int requested,double fps,double p95){
  requested=Math.max(0,Math.min(2,requested));
  if(!Double.isFinite(fps)||!Double.isFinite(p95)||fps<=0||p95<=0)return level;
  if(requested<level){
   level=requested;trial=false;trialWindows=0;
   return level;
  }
  if(trial){
   // Wait one full window for renderer/option changes to settle.
   if(++trialWindows<2)return level;
   boolean improved=(fps>=baselineFps*1.05&&p95<=baselineP95*1.05)
      ||(p95<=baselineP95*.90&&fps>=baselineFps*.95);
   trial=false;trialWindows=0;
   if(!improved){level--;cooldown=10;}
   return level;
  }
  if(cooldown>0){cooldown--;return level;}
  if(requested>level){
   baselineFps=fps;baselineP95=p95;level++;
   trial=true;trialWindows=0;
  }
  return level;
 }
 public void reset(){level=trialWindows=cooldown=0;trial=false;baselineFps=baselineP95=0;}
}
