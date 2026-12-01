package pl.venbu.core;

/** Independent, reversible rendering-option trials; no gameplay or input changes. */
public final class ModulePolicy {
 public static final int PARTICLES=1,SHADOWS=2,CHUNKS=4,ENTITIES=8,ALL=15;
 private final int allowed,preferred;
 private int learned;
 private int chosen,rejected,trial,age;
 private double baselineFps,baselineP95;
 public ModulePolicy(int allowed){this(allowed,0);}
 public ModulePolicy(int allowed,int preferred){this.allowed=allowed&ALL;this.preferred=preferred&this.allowed;}
 public int learned(){return learned;}
 public static int desired(int level){return level>=2?ALL:level>=1?PARTICLES|SHADOWS:0;}
 public int allowed(){return allowed;}
 public int chosen(){return chosen;}
 public int rejected(){return rejected;}
 public int trial(){return trial;}
 public int update(int level,int actual,double fps,double p95){
  int wanted=desired(level)&allowed;
  if(wanted==0){reset();return 0;}
  chosen&=wanted;rejected&=wanted;
  // Do not attribute changes that were rejected or overridden by the user.
  int lost=chosen&~actual;
  rejected|=lost;chosen&=actual;learned&=~lost;
  if((trial&chosen)==0){trial=0;age=0;}
  else if(lost!=0){chosen&=~trial;trial=0;age=0;return chosen;}
  if(!Double.isFinite(fps)||!Double.isFinite(p95)||fps<=0||p95<=0)return chosen;
  if(trial!=0){
   if(++age<2)return chosen;
   boolean improved=(fps>=baselineFps*1.05&&p95<=baselineP95*1.05)
      ||(p95<=baselineP95*.90&&fps>=baselineFps*.95);
   if(!improved){chosen&=~trial;rejected|=trial;learned&=~trial;}else{learned|=trial;}
   trial=age=0;
   return chosen;
  }
  int remaining=wanted&~(chosen|rejected);
  if(remaining!=0){
   int prioritized=remaining&(learned|preferred);
   trial=Integer.lowestOneBit(prioritized!=0?prioritized:remaining);
   chosen|=trial;baselineFps=fps;baselineP95=p95;age=0;
  }
  return chosen;
 }
 public void reset(){chosen=rejected=trial=age=0;baselineFps=baselineP95=0;}
}
