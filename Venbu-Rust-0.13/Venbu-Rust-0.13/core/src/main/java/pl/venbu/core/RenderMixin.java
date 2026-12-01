package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.particle.ParticlesMode;
import net.minecraft.client.render.ChunkBuilderMode;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
@Mixin(MinecraftClient.class)
public abstract class RenderMixin {
 @Unique private final boolean venbu$metrics=Boolean.getBoolean("venbu.metrics");
 @Unique private final FrameController venbu$controller=new FrameController(venbu$metrics);
 @Unique private final OptionOverride<ParticlesMode> venbu$particles=new OptionOverride<>();
 @Unique private final OptionOverride<Boolean> venbu$shadows=new OptionOverride<>();
 @Unique private final OptionOverride<Double> venbu$entities=new OptionOverride<>();
 @Unique private final OptionOverride<ChunkBuilderMode> venbu$chunks=new OptionOverride<>();
 @Unique private long venbu$lastOptions, venbu$targetPoll, venbu$baseline, venbu$seenWindow;
 @Unique private final AdaptiveGuard venbu$guard=new AdaptiveGuard();
 @Unique private final boolean venbu$feedback=Boolean.parseBoolean(System.getProperty("venbu.feedback","true"));
 @Unique private final boolean venbu$alternateRenderer=FabricLoader.getInstance().isModLoaded("sodium")||FabricLoader.getInstance().isModLoaded("embeddium");
 @Unique private boolean venbu$wasActive;
 @Unique private Object venbu$lastWorld;
 @Unique private int venbu$effectiveTarget=120;
 @Unique private int venbu$lastLevel=-1;
 @Unique private final MemoryMonitor venbu$memory=venbu$metrics?new MemoryMonitor():null;
 @Unique private final int venbu$target=Integer.getInteger("venbu.targetFps",0);
 @Unique private final boolean venbu$adaptive=Boolean.getBoolean("venbu.adaptive");
 @Inject(method="render",at=@At("HEAD"))
 private void venbu$render(boolean tick,CallbackInfo ci){
  if(!venbu$adaptive&&!venbu$metrics)return;
  MinecraftClient mc=(MinecraftClient)(Object)this;
  long now=System.nanoTime();
  boolean active=mc.world!=null&&mc.currentScreen==null&&mc.isWindowFocused();
  if(venbu$lastWorld!=mc.world||active!=venbu$wasActive){venbu$controller.reset();venbu$lastWorld=mc.world;venbu$wasActive=active;venbu$seenWindow=0;venbu$guard.reset();venbu$targetPoll=0;venbu$baseline=now;if(venbu$metrics&&active)venbu$memory.gcMillis();}
  if(active&&(now-venbu$targetPoll>=1_000_000_000L||venbu$targetPoll==0)){venbu$targetPoll=now;venbu$effectiveTarget=AdaptivePolicy.effectiveTarget(venbu$target,mc.options.getMaxFps().getValue(),mc.getWindow().getRefreshRate(),mc.options.getEnableVsync().getValue());}
  int level=venbu$controller.sample(now,active,venbu$effectiveTarget);
  if(!venbu$controller.ready){venbu$seenWindow=0;venbu$guard.reset();}
  boolean fresh=venbu$controller.ready&&venbu$controller.completedWindows!=venbu$seenWindow;
  if(fresh)venbu$seenWindow=venbu$controller.completedWindows;
  if(!venbu$adaptive||!active)level=0;
  else if(venbu$feedback)level=fresh?venbu$guard.update(level,venbu$controller.fps,venbu$controller.p95):venbu$guard.level();
  // Apply on transitions, otherwise at most four times per second.
  if(venbu$adaptive&&(level!=venbu$lastLevel||(level>0&&now-venbu$lastOptions>=250_000_000L))){
  venbu$lastLevel=level;venbu$lastOptions=now;
  var particles=mc.options.getParticles();
  var particleValue=particles.getValue();
  venbu$particles.apply(particles,AdaptivePolicy.reduceParticles(level),particleValue==ParticlesMode.ALL?ParticlesMode.DECREASED:particleValue);
  venbu$shadows.apply(mc.options.getEntityShadows(),AdaptivePolicy.reduceShadows(level),false);
  var chunks=mc.options.getChunkBuilderMode();
  var chunkValue=chunks.getValue();
  venbu$chunks.apply(chunks,!venbu$alternateRenderer&&AdaptivePolicy.deferChunks(level),chunkValue==ChunkBuilderMode.NEARBY?ChunkBuilderMode.PLAYER_AFFECTED:chunkValue);
  var entities=mc.options.getEntityDistanceScaling();
  venbu$entities.apply(entities,level>=2,AdaptivePolicy.entityScale(entities.getValue(),level));
  }
  if(active&&fresh&&venbu$metrics){
   long elapsed=(now-venbu$baseline)/1_000_000L;venbu$baseline=now;Runtime r=Runtime.getRuntime();long gc=venbu$memory.gcMillis();long used=r.totalMemory()-r.freeMemory(),max=r.maxMemory();
   System.out.printf(java.util.Locale.ROOT,"VENBU_METRICS fps=%.1f p95_ms=%.2f low1_fps=%.1f low01_fps=%.1f heap_mib=%d gc_ms=%d memory_pressure=%b gc_pressure=%d target=%d level=%d frames=%d window_ns=%d retained=%d gc_window_ms=%d feedback_cooldown=%b%n",venbu$controller.fps,venbu$controller.p95,venbu$controller.low,venbu$controller.low01,used/1048576,gc,AdaptivePolicy.memoryPressure(used,max),AdaptivePolicy.pressureLevel(used,max,gc,elapsed),venbu$effectiveTarget,level,venbu$controller.windowFrames,venbu$controller.windowNanos,venbu$controller.retainedSamples,elapsed,venbu$guard.coolingDown());
  }
 }
}
