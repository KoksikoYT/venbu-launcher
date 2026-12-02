package pl.venbu.core.mixin;
import pl.venbu.core.*;
import java.util.Queue;
import net.minecraft.client.render.chunk.ChunkBuilder;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

@Mixin(ChunkBuilder.class)
public abstract class ChunkUploadMixin {
 @Unique private static final boolean venbu$enabled=Boolean.getBoolean("venbu.adaptive")&&Boolean.getBoolean("venbu.smartChunks");
 @Redirect(method="upload",at=@At(value="INVOKE",target="Ljava/util/Queue;poll()Ljava/lang/Object;",ordinal=0),require=0)
 private Object venbu$budgetPoll(Queue<?> queue){
  if(venbu$enabled&&!queue.isEmpty()&&!ChunkUploadBudget.permits())return null;
  Object job=queue.poll();
  if(venbu$enabled&&job!=null)ChunkUploadBudget.served();
  return job;
 }
}
