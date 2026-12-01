package pl.venbu.core;
import java.util.Arrays;
public final class FrameController {
 private final long[] samples=new long[4096];
 private int count,cursor,bad,good,level,lastTarget;
 private long last,window,frames,total;
 public double fps,p95,low,low01;
 public boolean ready;
 public int sample(long now,boolean active,int target){
  if(!active){if(last!=0||ready)reset();return 0;}
  if(lastTarget!=target){reset();lastTarget=target;}
  if(last==0){last=window=now;return level;}
  long dt=now-last;last=now;
  if(dt<=0)return level;
  // Suspend/resume, debugger pauses and long focus stalls are not gameplay samples.
  if(dt>2_000_000_000L){reset();lastTarget=target;last=window=now;return 0;}
  frames++;total+=dt;
  samples[cursor]=dt;cursor=(cursor+1)%samples.length;count=Math.min(count+1,samples.length);
  if(now-window<3_000_000_000L)return level;
  // The window is discarded below; sorting its buffer in place avoids copying.
  Arrays.sort(samples,0,count);
  fps=1e9*frames/total;p95=samples[(int)((count-1)*.95)]/1e6;
  low=tailFps(.01);low01=tailFps(.001);ready=true;
  double budget=1000.0/Math.max(10,target);
  if(p95>budget*1.25 && fps<target*.95){bad++;good=0;}else if(fps>=target*.96 && p95<=budget*1.10){good++;bad=0;}else{bad=good=0;}
  if(bad>=2){level=Math.min(2,level+1);bad=0;}if(good>=5){level=Math.max(0,level-1);good=0;}
  count=cursor=0;frames=total=0;window=now;return level;
 }
 private double tailFps(double fraction){int n=Math.max(1,(int)Math.ceil(count*fraction));double sum=0;for(int i=count-n;i<count;i++)sum+=samples[i];return 1e9*n/sum;}
 public void reset(){last=window=frames=total=0;count=cursor=bad=good=level=lastTarget=0;ready=false;fps=p95=low=low01=0;}
}
