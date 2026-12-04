package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.hud.InGameHud;
import net.minecraft.client.render.RenderTickCounter;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(InGameHud.class)
public abstract class HudMixin {
 @Inject(method="render",at=@At("TAIL"),require=0)
 private void venbu$hud(DrawContext context,RenderTickCounter ticks,CallbackInfo ci){
  var mc=MinecraftClient.getInstance();
  VenbuHud.render(context,mc,mc.getWindow().getScaledWidth(),mc.getWindow().getScaledHeight(),false);
 }
}
