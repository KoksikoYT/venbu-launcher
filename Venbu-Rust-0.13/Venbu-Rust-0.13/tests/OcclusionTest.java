import java.util.Set;
import pl.venbu.core.OcclusionManager;
import pl.venbu.core.ModulePolicy;
public class OcclusionTest{
 private static void check(boolean b){if(!b)throw new AssertionError();}
 public static void main(String[] args){
  var vanilla=new OcclusionManager(Set.<String>of()::contains);
  check(vanilla.owners()==0&&vanilla.allowChunkHooks()&&vanilla.allowAtlasCache()&&vanilla.allowParticleCache());
  check(vanilla.allowedModules(ModulePolicy.ALL)==ModulePolicy.ALL);
  var pack=new OcclusionManager(Set.of("sodium","entityculling","moreculling","particle_core")::contains);
  check(pack.owners()==31&&!pack.allowChunkHooks()&&!pack.allowAtlasCache()&&!pack.allowParticleCache());
  check(pack.allowedModules(ModulePolicy.ALL)==(ModulePolicy.PARTICLES|ModulePolicy.SHADOWS));
  check(pack.allowedModules(0)==0&&pack.allowedModules(ModulePolicy.ENTITIES)==0);
  var surface=new OcclusionManager(Set.of("moreculling")::contains);
  check(surface.owners()==OcclusionManager.SURFACE_CULLING&&surface.allowChunkHooks());
  var atlas=new OcclusionManager(Set.of("modernfix")::contains);
  check(!atlas.allowAtlasCache()&&atlas.allowChunkHooks()&&atlas.allowParticleCache());
  var other=new OcclusionManager(Set.of("optifine")::contains);
  check(!other.allowChunkHooks()&&!other.allowAtlasCache()&&!other.allowParticleCache());
  System.out.println("Occlusion policy PASS");
 }
}
