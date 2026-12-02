package pl.venbu.core.mixin;
import pl.venbu.core.*;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.hud.DebugHud;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
/** Only the right diagnostic F3 text, never gameplay HUD or input. Singleplayer only. */
@Mixin(DebugHud.class)
public abstract class DebugHudMixin {
 @Unique private List<String> venbu$cached;
 @Unique private java.lang.ref.WeakReference<Object> venbu$world;
 @Unique private long venbu$time;
 @Unique private boolean venbu$cacheHit;
 @Unique private final boolean venbu$enabled=Boolean.getBoolean("venbu.adaptive")&&Boolean.getBoolean("venbu.experimentalHudCache");
 @Inject(method="getRightText",at=@At("HEAD"),cancellable=true,require=0)
 private void venbu$read(CallbackInfoReturnable<List<String>> cir){
  venbu$cacheHit=false;
  if(!venbu$enabled)return;
  MinecraftClient mc=MinecraftClient.getInstance();
  if(!mc.isInSingleplayer()||mc.world==null||mc.currentScreen!=null){venbu$cached=null;venbu$world=null;return;}
  if(venbu$world!=null&&venbu$world.get()==mc.world&&venbu$cached!=null&&AdaptivePolicy.hudCacheFresh(System.nanoTime(),venbu$time)){
   venbu$cacheHit=true;
   cir.setReturnValue(new ArrayList<>(venbu$cached));
  }
 }
 @Inject(method="getRightText",at=@At("RETURN"),require=0)
 private void venbu$write(CallbackInfoReturnable<List<String>> cir){
  if(!venbu$enabled||venbu$cacheHit)return;
  MinecraftClient mc=MinecraftClient.getInstance();
  if(mc.isInSingleplayer()&&mc.world!=null&&mc.currentScreen==null&&cir.getReturnValue()!=null){venbu$world=new java.lang.ref.WeakReference<>(mc.world);venbu$time=System.nanoTime();venbu$cached=new ArrayList<>(cir.getReturnValue());}
 }
}
