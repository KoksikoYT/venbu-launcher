package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.screen.TitleScreen;
import net.minecraft.client.gui.screen.GameMenuScreen;
import org.lwjgl.glfw.GLFW;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MinecraftClient.class)
public abstract class ModManagerMixin {
 @Unique private boolean venbu$managerKey;
 @Inject(method="tick",at=@At("TAIL"),require=0)
 private void venbu$manager(CallbackInfo ci){
  MinecraftClient mc=(MinecraftClient)(Object)this;
  if(!mc.isWindowFocused()||mc.getWindow()==null){venbu$managerKey=false;return;}
  if(!(mc.currentScreen instanceof TitleScreen)&&!(mc.currentScreen instanceof GameMenuScreen)){venbu$managerKey=false;return;}
  long window=mc.getWindow().getHandle();
  boolean down=(GLFW.glfwGetKey(window,GLFW.GLFW_KEY_LEFT_CONTROL)==GLFW.GLFW_PRESS||GLFW.glfwGetKey(window,GLFW.GLFW_KEY_RIGHT_CONTROL)==GLFW.GLFW_PRESS)&&GLFW.glfwGetKey(window,GLFW.GLFW_KEY_M)==GLFW.GLFW_PRESS;
  if(down&&!venbu$managerKey){venbu$managerKey=true;mc.setScreen(new VenbuModManagerScreen(mc.currentScreen));}
  else venbu$managerKey=down;
 }
}
