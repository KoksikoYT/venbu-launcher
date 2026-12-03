package pl.venbu.core;
import org.lwjgl.opengl.GL;
import org.lwjgl.opengl.GL11;

/** Dedicated-memory estimate only where NVX exposes supported counters. Unknown is -1. */
public final class VramMonitor {
 private static final int TOTAL=0x9047,AVAILABLE=0x9049;
 private long next;
 private boolean unsupported;
 private int total=-1,free=-1;
 public void sample(long now){
  if(unsupported||(next!=0&&now-next<0))return;
  next=now+10_000_000_000L;
  try{
   if(!GL.getCapabilities().GL_NVX_gpu_memory_info){unsupported=true;return;}
   int t=GL11.glGetInteger(TOTAL),f=GL11.glGetInteger(AVAILABLE);
   if(t<=0||f<0||f>t){total=free=-1;return;}
   total=t/1024;free=f/1024;
  }catch(RuntimeException|LinkageError e){unsupported=true;total=free=-1;}
 }
 public int totalMiB(){return total;}
 public int freeMiB(){return free;}
 public boolean pressure(){return total>0&&free>=0&&free/(double)total<.10;}
}
