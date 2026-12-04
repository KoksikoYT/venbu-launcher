package pl.venbu.core.mixin;
import pl.venbu.core.*;
import com.mojang.blaze3d.systems.RenderSystem;
import net.minecraft.client.texture.Sprite;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Cache the exact deterministic animation lookup, never the random overload. */
@Mixin(targets="net.minecraft.client.particle.ParticleManager$SimpleSpriteProvider")
public abstract class ParticleSpriteMixin {
 @Unique private int venbu$age,venbu$maxAge;
 @Unique private volatile Sprite venbu$sprite;
 @Inject(method="getSprite(II)Lnet/minecraft/client/texture/Sprite;",at=@At("HEAD"),cancellable=true)
 private void venbu$lookup(int age,int maxAge,CallbackInfoReturnable<Sprite> cir){
  if(!RenderSystem.isOnRenderThread())return;
  Sprite cached=venbu$sprite;
  if(cached!=null&&age==venbu$age&&maxAge==venbu$maxAge)cir.setReturnValue(cached);
 }
 @Inject(method="getSprite(II)Lnet/minecraft/client/texture/Sprite;",at=@At("RETURN"))
 private void venbu$remember(int age,int maxAge,CallbackInfoReturnable<Sprite> cir){
  if(!RenderSystem.isOnRenderThread())return;
  venbu$age=age;venbu$maxAge=maxAge;venbu$sprite=cir.getReturnValue();
 }
 @Inject(method="setSprites",at=@At("HEAD"))
 private void venbu$invalidate(CallbackInfo ci){venbu$sprite=null;}
}
