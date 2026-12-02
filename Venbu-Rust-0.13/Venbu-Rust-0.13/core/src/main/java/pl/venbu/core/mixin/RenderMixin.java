package pl.venbu.core.mixin;
import pl.venbu.core.*;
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
 @Unique private final boolean venbu$adaptive=Boolean.getBoolean("venbu.adaptive");
 @Unique private final boolean venbu$profile=venbu$metrics&&Boolean.getBoolean("venbu.profileRender");
 @Unique private final boolean venbu$alternateRenderer=FabricLoader.getInstance().isModLoaded("sodium")||FabricLoader.getInstance().isModLoaded("embeddium");
 @Unique private final int venbu$allowed=Integer.getInteger("venbu.modules",ModulePolicy.ALL)&(venbu$alternateRenderer?ModulePolicy.ALL&~ModulePolicy.CHUNKS:ModulePolicy.ALL);
 @Unique private final ModulePolicy venbu$policy=new ModulePolicy(venbu$allowed,Integer.getInteger("venbu.preferred",0));
 @Unique private final FrameController venbu$controller=new FrameController(venbu$metrics);
 @Unique private final OptionOverride<ParticlesMode> venbu$particles=new OptionOverride<>();
 @Unique private final OptionOverride<Boolean> venbu$shadows=new OptionOverride<>();
 @Unique private final OptionOverride<Double> venbu$entities=new OptionOverride<>();
 @Unique private final OptionOverride<ChunkBuilderMode> venbu$chunks=new OptionOverride<>();
 @Unique private final MemoryMonitor venbu$memory=venbu$metrics?new MemoryMonitor():null;
 @Unique private final MetricsReporter venbu$reporter=venbu$metrics?new MetricsReporter():null;
 @Unique private final int venbu$target=Integer.getInteger("venbu.targetFps",0);
 @Unique private long venbu$lastOptions,venbu$targetPoll,venbu$baseline,venbu$seenWindow;
 @Unique private final boolean venbu$smartChunks=venbu$adaptive&&!venbu$alternateRenderer&&Boolean.getBoolean("venbu.smartChunks")&&(venbu$allowed&ModulePolicy.CHUNKS)!=0;
 @Unique private final RenderProfiler venbu$profiler=venbu$profile?new RenderProfiler():null;
 @Unique private boolean venbu$wasActive;
 @Unique private Object venbu$lastWorld;
 @Unique private int venbu$effectiveTarget=120,venbu$lastMask=-1,venbu$actualMask;

 @Inject(method="render",at=@At("HEAD"))
 private void venbu$render(boolean tick,CallbackInfo ci){
  if(!venbu$adaptive&&!venbu$metrics)return;
  MinecraftClient mc=(MinecraftClient)(Object)this;
  long now=System.nanoTime();
  boolean active=mc.world!=null&&mc.currentScreen==null&&mc.isWindowFocused();
  if(venbu$lastWorld!=mc.world||active!=venbu$wasActive){
   venbu$controller.reset();venbu$lastWorld=mc.world;venbu$wasActive=active;
   venbu$seenWindow=0;venbu$policy.reset();venbu$targetPoll=0;venbu$baseline=now;
   if(venbu$profile)venbu$profiler.reset();
   if(venbu$smartChunks)ChunkUploadBudget.reset();
   if(venbu$metrics&&active)venbu$memory.gcMillis();
  }
  if(active&&(now-venbu$targetPoll>=1_000_000_000L||venbu$targetPoll==0)){
   venbu$targetPoll=now;venbu$effectiveTarget=AdaptivePolicy.effectiveTarget(venbu$target,mc.options.getMaxFps().getValue(),mc.getWindow().getRefreshRate(),mc.options.getEnableVsync().getValue());
  }
  int level=venbu$controller.sample(now,active,venbu$effectiveTarget);
  if(!venbu$controller.ready&&venbu$seenWindow!=0){
   venbu$seenWindow=0;venbu$policy.reset();venbu$baseline=now;
   if(venbu$profile)venbu$profiler.reset();
   if(venbu$smartChunks)ChunkUploadBudget.reset();
   if(venbu$metrics&&active)venbu$memory.gcMillis();
  }
  boolean fresh=venbu$controller.ready&&venbu$controller.completedWindows!=venbu$seenWindow;
  int measuredMask=venbu$actualMask,measuredTrial=venbu$policy.trial();
  if(fresh)venbu$seenWindow=venbu$controller.completedWindows;
  int mask=0;
  if(venbu$adaptive&&active&&venbu$controller.ready){
   mask=fresh?venbu$policy.update(level,measuredMask,venbu$controller.fps,venbu$controller.p95):venbu$policy.chosen();
  }
  if(venbu$adaptive&&(mask!=venbu$lastMask||(mask!=0&&now-venbu$lastOptions>=250_000_000L))){
   venbu$lastMask=mask;venbu$lastOptions=now;
   var particles=mc.options.getParticles();var particleValue=particles.getValue();
   venbu$particles.apply(particles,(mask&ModulePolicy.PARTICLES)!=0,particleValue==ParticlesMode.ALL?ParticlesMode.DECREASED:particleValue);
   venbu$shadows.apply(mc.options.getEntityShadows(),(mask&ModulePolicy.SHADOWS)!=0,false);
   var chunks=mc.options.getChunkBuilderMode();var chunkValue=chunks.getValue();
   venbu$chunks.apply(chunks,(mask&ModulePolicy.CHUNKS)!=0,chunkValue==ChunkBuilderMode.NEARBY?ChunkBuilderMode.PLAYER_AFFECTED:chunkValue);
   var entities=mc.options.getEntityDistanceScaling();
   venbu$entities.apply(entities,(mask&ModulePolicy.ENTITIES)!=0,AdaptivePolicy.entityScale(entities.getValue(),2));
   venbu$actualMask=(venbu$particles.engaged()?ModulePolicy.PARTICLES:0)|(venbu$shadows.engaged()?ModulePolicy.SHADOWS:0)|(venbu$chunks.engaged()?ModulePolicy.CHUNKS:0)|(venbu$entities.engaged()?ModulePolicy.ENTITIES:0);
  }
  if(active&&fresh&&venbu$metrics){
   long elapsed=(now-venbu$baseline)/1_000_000L;venbu$baseline=now;
   Runtime r=Runtime.getRuntime();long gc=venbu$memory.gcMillis();long used=r.totalMemory()-r.freeMemory(),max=r.maxMemory();
   var perf=venbu$profile?venbu$profiler.take():new RenderProfiler.Stats(0,0,-1,0);
   var uploads=venbu$smartChunks?ChunkUploadBudget.takeStats():new ChunkUploadBudget.Stats(0,0,0);
   venbu$reporter.publish(new MetricsReporter.Sample(venbu$controller.fps,venbu$controller.p95,venbu$controller.low,venbu$controller.low01,used/1048576,gc,AdaptivePolicy.memoryPressure(used,max),AdaptivePolicy.pressureLevel(used,max,gc,elapsed),venbu$effectiveTarget,measuredMask==0?0:(measuredMask&(ModulePolicy.CHUNKS|ModulePolicy.ENTITIES))!=0?2:1,venbu$controller.windowFrames,venbu$controller.windowNanos,venbu$controller.retainedSamples,elapsed,measuredMask,venbu$policy.rejected(),measuredTrial,venbu$controller.windowStutters,venbu$controller.maxFrameMs,venbu$alternateRenderer,perf.wallMs(),venbu$policy.learned(),perf.cpuMs(),perf.cpuRatio(),perf.samples(),uploads.jobs(),uploads.deferrals(),uploads.nanos()));
  }
  if(venbu$smartChunks&&active&&mc.isInSingleplayer())ChunkUploadBudget.arm(venbu$effectiveTarget,venbu$controller.ready?venbu$controller.p95:0);
  if(venbu$profile&&active)venbu$profiler.begin();
 }
 @Inject(method="render",at=@At("RETURN"))
 private void venbu$renderEnd(boolean tick,CallbackInfo ci){
  if(venbu$smartChunks)ChunkUploadBudget.disarm();
  if(venbu$profile)venbu$profiler.end();
 }
}
