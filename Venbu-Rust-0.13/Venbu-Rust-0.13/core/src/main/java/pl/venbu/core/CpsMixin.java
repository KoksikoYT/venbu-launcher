package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.Mouse;
import org.lwjgl.glfw.GLFW;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Mouse.class)
public abstract class CpsMixin {
 @Inject(method="onMouseButton",at=@At("HEAD"),require=0)
 private void venbu$click(long window,int button,int action,int mods,CallbackInfo ci){
  if(action!=GLFW.GLFW_PRESS||(button!=0&&button!=1))return;
  var mc=MinecraftClient.getInstance();
  if(mc!=null&&mc.currentScreen==null&&mc.world!=null&&mc.isWindowFocused()&&window==mc.getWindow().getHandle()&&HudSettings.widget(HudSettings.get(mc),4).enabled)VenbuHud.click(button);
 }
}
