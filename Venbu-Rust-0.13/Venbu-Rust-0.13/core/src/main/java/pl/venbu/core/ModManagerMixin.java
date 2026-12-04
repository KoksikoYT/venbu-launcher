package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.screen.TitleScreen;
import net.minecraft.client.gui.screen.GameMenuScreen;
import net.minecraft.client.Keyboard;
import org.lwjgl.glfw.GLFW;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Process only the physical right-Shift press, never key repeat or text input.
 * No per-tick native key polling. Leave ordinary controls and other screens alone. */
@Mixin(Keyboard.class)
public abstract class ModManagerMixin {
 @Inject(method="onKey",at=@At("HEAD"),cancellable=true,require=0)
 private void venbu$manager(long window,int key,int scancode,int action,int modifiers,CallbackInfo ci){
  if(key!=GLFW.GLFW_KEY_RIGHT_SHIFT||action!=GLFW.GLFW_PRESS||(modifiers&(GLFW.GLFW_MOD_CONTROL|GLFW.GLFW_MOD_ALT|GLFW.GLFW_MOD_SUPER))!=0)return;
  MinecraftClient mc=MinecraftClient.getInstance();
  if(mc==null||!mc.isWindowFocused()||mc.getWindow()==null||window!=mc.getWindow().getHandle())return;
  var screen=mc.currentScreen;
  if(screen instanceof HudEditorScreen editor){editor.close();ci.cancel();return;}
  if(screen instanceof VenbuModManagerScreen manager){manager.close();ci.cancel();return;}
  if(screen!=null&&!(screen instanceof TitleScreen)&&!(screen instanceof GameMenuScreen))return;
  if(screen==null&&mc.world==null)return;
  mc.setScreen(new VenbuModManagerScreen(screen));
  ci.cancel();
 }
}
