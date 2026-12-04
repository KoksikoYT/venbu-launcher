package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.TitleScreen;
import net.minecraft.client.gui.screen.GameMenuScreen;
/** Public bridge called by code injected into Minecraft classes, outside the Mixin package. */
public final class HudRuntime {
 private HudRuntime(){}
 public static void render(DrawContext context,MinecraftClient mc){
  if(mc!=null&&mc.getWindow()!=null)VenbuHud.render(context,mc,mc.getWindow().getScaledWidth(),mc.getWindow().getScaledHeight(),false);
 }
 public static void click(MinecraftClient mc,int button){
  if(HudSettings.widget(HudSettings.get(mc),4).enabled)VenbuHud.click(button);
 }
 public static boolean toggleManager(MinecraftClient mc){
  var screen=mc.currentScreen;
  if(screen instanceof HudEditorScreen editor){editor.close();return true;}
  if(screen instanceof VenbuModManagerScreen manager){manager.close();return true;}
  if(screen!=null&&!(screen instanceof TitleScreen)&&!(screen instanceof GameMenuScreen))return false;
  if(screen==null&&mc.world==null)return false;
  mc.setScreen(new VenbuModManagerScreen(screen));return true;
 }
}
