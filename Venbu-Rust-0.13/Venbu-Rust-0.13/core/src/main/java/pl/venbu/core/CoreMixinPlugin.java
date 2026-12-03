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
  boolean adaptive=Boolean.getBoolean("venbu.adaptive");
  boolean metrics=Boolean.getBoolean("venbu.metrics");
  if(mixin.endsWith(".RenderMixin"))return adaptive||metrics;
  var loader=FabricLoader.getInstance();
  if(mixin.endsWith(".SpriteLookupMixin"))return adaptive&&!loader.isModLoaded("modernfix")&&!loader.isModLoaded("optifine")&&!loader.isModLoaded("iris")&&!loader.isModLoaded("sodium")&&!loader.isModLoaded("embeddium");
  if(mixin.endsWith(".ParticleSpriteMixin"))return adaptive&&!loader.isModLoaded("particle_core")&&!loader.isModLoaded("particle-core")&&!loader.isModLoaded("optifine");
  if(mixin.endsWith(".DebugHudMixin"))return adaptive&&Boolean.getBoolean("venbu.experimentalHudCache");
  if(mixin.endsWith(".ChunkUploadMixin")||mixin.endsWith(".WorldRenderScopeMixin")){
   return adaptive&&Boolean.getBoolean("venbu.smartChunks")&&(Integer.getInteger("venbu.modules",15)&4)!=0
    &&!FabricLoader.getInstance().isModLoaded("sodium")&&!FabricLoader.getInstance().isModLoaded("embeddium");
  }
  return false;
 }
 public void acceptTargets(Set<String> mine,Set<String> others){}
 public List<String> getMixins(){return null;}
 public void preApply(String target,ClassNode node,String mixin,IMixinInfo info){}
 public void postApply(String target,ClassNode node,String mixin,IMixinInfo info){}
}
