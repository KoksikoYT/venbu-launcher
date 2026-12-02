package pl.venbu.core.mixin;
import pl.venbu.core.*;
import net.minecraft.client.render.WorldRenderer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(WorldRenderer.class)
public abstract class WorldRenderScopeMixin {
 @Inject(method="render",at=@At("HEAD"),require=0)
 private void venbu$beginWorldRender(CallbackInfo ci){ChunkUploadBudget.beginWorldRender();}
 @Inject(method="render",at=@At("RETURN"),require=0)
 private void venbu$endWorldRender(CallbackInfo ci){ChunkUploadBudget.exit();}
}
