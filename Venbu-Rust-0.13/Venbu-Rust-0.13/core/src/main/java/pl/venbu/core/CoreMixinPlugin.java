package pl.venbu.core;
import java.util.List;
import java.util.Set;
import net.fabricmc.loader.api.FabricLoader;
import org.objectweb.asm.tree.ClassNode;
import org.spongepowered.asm.mixin.extensibility.IMixinConfigPlugin;
import org.spongepowered.asm.mixin.extensibility.IMixinInfo;

/** Skip optional transformations entirely when their feature is disabled. */
public final class CoreMixinPlugin implements IMixinConfigPlugin {
 public void onLoad(String mixinPackage){}
 public String getRefMapperConfig(){return null;}
 public boolean shouldApplyMixin(String target,String mixin){
  if(Boolean.getBoolean("venbu.safeMode"))return false;
  if(mixin.endsWith(".CrashReportMixin")||mixin.endsWith(".ModManagerMixin")||mixin.endsWith(".HudMixin")||mixin.endsWith(".CpsMixin"))return true;
  boolean adaptive=Boolean.getBoolean("venbu.adaptive");
  boolean metrics=Boolean.getBoolean("venbu.metrics");
  if(mixin.endsWith(".RenderMixin"))return adaptive||metrics;
  var policy=new OcclusionManager(FabricLoader.getInstance()::isModLoaded);
  if(mixin.endsWith(".SpriteLookupMixin"))return adaptive&&policy.allowAtlasCache();
  if(mixin.endsWith(".ParticleSpriteMixin"))return adaptive&&policy.allowParticleCache();
  if(mixin.endsWith(".DebugHudMixin"))return adaptive&&Boolean.getBoolean("venbu.experimentalHudCache");
  if(mixin.endsWith(".ChunkUploadMixin")||mixin.endsWith(".WorldRenderScopeMixin")){
   return adaptive&&Boolean.getBoolean("venbu.smartChunks")&&(Integer.getInteger("venbu.modules",15)&4)!=0
    &&policy.allowChunkHooks();
  }
  return false;
 }
 public void acceptTargets(Set<String> mine,Set<String> others){}
 public List<String> getMixins(){return null;}
 public void preApply(String target,ClassNode node,String mixin,IMixinInfo info){}
 public void postApply(String target,ClassNode node,String mixin,IMixinInfo info){}
}
