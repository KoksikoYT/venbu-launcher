package pl.venbu.core.mixin;
import pl.venbu.core.*;
import com.mojang.blaze3d.systems.RenderSystem;
import net.minecraft.client.texture.Sprite;
import net.minecraft.client.texture.SpriteAtlasTexture;
import net.minecraft.util.Identifier;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** A single identity hit per atlas, no duplicated textures or GL allocations. */
@Mixin(SpriteAtlasTexture.class)
public abstract class SpriteLookupMixin {
 @Unique private volatile LastLookup<Identifier,Sprite> venbu$lookup;
 @Inject(method="getSprite",at=@At("HEAD"),cancellable=true)
 private void venbu$lookup(Identifier id,CallbackInfoReturnable<Sprite> cir){
  if(!RenderSystem.isOnRenderThread())return;
  var lookup=venbu$lookup;if(lookup==null)return;
  Sprite cached=lookup.get(id);
  if(cached!=null)cir.setReturnValue(cached);
 }
 @Inject(method="getSprite",at=@At("RETURN"))
 private void venbu$remember(Identifier id,CallbackInfoReturnable<Sprite> cir){
  if(!RenderSystem.isOnRenderThread())return;
  var lookup=venbu$lookup;if(lookup==null){lookup=new LastLookup<>();venbu$lookup=lookup;}
  lookup.put(id,cir.getReturnValue());
 }
 @Inject(method={"upload","clear"},at=@At("HEAD"))
 private void venbu$invalidate(CallbackInfo ci){venbu$lookup=null;}
}
