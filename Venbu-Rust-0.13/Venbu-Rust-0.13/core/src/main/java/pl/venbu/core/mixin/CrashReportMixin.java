package pl.venbu.core.mixin;
import pl.venbu.core.*;
import java.util.Objects;
import net.minecraft.util.crash.CrashReportSection;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

/** Preserve original crash evidence even when a stack frame has no source filename. */
@Mixin(CrashReportSection.class)
public abstract class CrashReportMixin {
 @Redirect(method="shouldGenerateStackTrace",at=@At(value="INVOKE",target="Ljava/lang/String;equals(Ljava/lang/Object;)Z"),require=0)
 private boolean venbu$nullSafeStackComparison(String left,Object right){
  return Objects.equals(left,right);
 }
}
