package pl.venbu.core;

import java.util.function.Predicate;

/** Immutable ownership policy. No duplicate visibility pass or GPU queries. */
public final class OcclusionManager {
 public static final int RENDERER=1,ENTITY_CULLING=2,SURFACE_CULLING=4,PARTICLE_OWNER=8,ATLAS_OWNER=16;
 private final int owners;
 public OcclusionManager(Predicate<String> loaded){
  int flags=0;
  boolean replacement=loaded.test("sodium")||loaded.test("embeddium");
  boolean optifine=loaded.test("optifine");
  if(replacement||optifine)flags|=RENDERER;
  if(loaded.test("entityculling")||loaded.test("entity-culling"))flags|=ENTITY_CULLING;
  if(loaded.test("moreculling")||loaded.test("more-culling")||loaded.test("cullleaves")||loaded.test("cull-less-leaves"))flags|=SURFACE_CULLING;
  if(loaded.test("particle_core")||loaded.test("particle-core")||optifine)flags|=PARTICLE_OWNER;
  if(replacement||optifine||loaded.test("iris")||loaded.test("modernfix"))flags|=ATLAS_OWNER;
  owners=flags;
 }
 public int owners(){return owners;}
 public boolean alternateRenderer(){return (owners&RENDERER)!=0;}
 public boolean allowChunkHooks(){return !alternateRenderer();}
 public boolean allowAtlasCache(){return (owners&ATLAS_OWNER)==0;}
 public boolean allowParticleCache(){return (owners&PARTICLE_OWNER)==0;}
 public int allowedModules(int requested){
  int mask=requested&ModulePolicy.ALL;
  if(!allowChunkHooks())mask&=~ModulePolicy.CHUNKS;
  // Preserve entity visibility when a dedicated culler is already available.
  // Distance reduction is not the same as occlusion, so this is a quality policy.
  if((owners&ENTITY_CULLING)!=0)mask&=~ModulePolicy.ENTITIES;
  return mask;
 }
}
