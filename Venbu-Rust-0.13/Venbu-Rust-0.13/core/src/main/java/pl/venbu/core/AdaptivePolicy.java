package pl.venbu.core;
/** Pure policy, independent of Minecraft mappings. Never changes simulation distance. */
public final class AdaptivePolicy {
 public static double entityScale(double current,int level){return level>=2?Math.min(current,0.85):current;}
 public static boolean reduceParticles(int level){return level>=1;}
 public static boolean reduceShadows(int level){return level>=1;}
 public static boolean memoryPressure(long used,long max){return max>0 && (double)used/max>=0.85;}
 public static int target(int requested){return Math.max(30,Math.min(360,requested));}
 private AdaptivePolicy(){}
}
