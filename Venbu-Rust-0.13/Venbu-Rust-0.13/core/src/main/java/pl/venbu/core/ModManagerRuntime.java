package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.screen.TitleScreen;
import net.minecraft.client.gui.screen.GameMenuScreen;
/** Public bridge for the read-only mod library; no HUD hooks. */
public final class ModManagerRuntime {
 private ModManagerRuntime(){}
 public static boolean toggleManager(MinecraftClient mc){
  var screen=mc.currentScreen;
  if(screen instanceof VenbuModManagerScreen manager){manager.close();return true;}
  if(screen!=null&&!(screen instanceof TitleScreen)&&!(screen instanceof GameMenuScreen)){if(Boolean.getBoolean("venbu.runtimeSmoke"))System.out.println("VENBU_SMOKE_MANAGER_BLOCKED_SCREEN "+screen.getClass().getName());return false;}
  if(screen==null&&mc.world==null)return false;
  mc.setScreen(new VenbuModManagerScreen(screen));
  if(Boolean.getBoolean("venbu.runtimeSmoke"))System.out.println("VENBU_SMOKE_MANAGER_OPENED");
  return true;
 }
}
