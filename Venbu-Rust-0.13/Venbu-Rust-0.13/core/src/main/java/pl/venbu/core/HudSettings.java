package pl.venbu.core;

import com.google.gson.Gson;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.MinecraftClient;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

final class HudSettings {
 static final String[] NAMES={"Inventory HUD","Armor HUD","FPS","Ping","CPS","Keystrokes","Potion HUD"};
 static final String[] KEYS={"inventory","armor","fps","ping","cps","keys","potions"};
 static final int[] WIDTH={162,80,74,74,90,66,156};
 static final int[] HEIGHT={54,30,17,17,17,39,66};
 static final class Widget {
  boolean enabled;
  double x,y;
  float scale=1;
  int color=0xffffca38;
 }
 static final class Profile {
  Map<String,Widget> widgets=new LinkedHashMap<>();
 }
 static final class Store {
  boolean perServer=false;
  Map<String,Profile> profiles=new LinkedHashMap<>();
 }
 private static final Gson GSON=new Gson();
 private static final Path FILE=FabricLoader.getInstance().getConfigDir().resolve("venbu-hud.json");
 private static Store store;
 private static Profile active;
 private static String context="";
 private static Object lastServer;
 private static boolean lastSingle,lastMode;
 static void init(){
  if(store!=null)return;
  try{
   if(Files.isRegularFile(FILE)&&Files.size(FILE)<256*1024)store=GSON.fromJson(Files.readString(FILE),Store.class);
  }catch(Exception ignored){}
  if(store==null)store=new Store();
  if(store.profiles==null)store.profiles=new LinkedHashMap<>();
 }
 private static Profile defaults(){
  Profile p=new Profile();
  for(int i=0;i<KEYS.length;i++){
   Widget w=new Widget();w.enabled=i==0||i==2;
   w.x=switch(i){case 0->.5;case 1,6->.98;default->.02;};
   w.y=switch(i){case 0->-1;case 1->.65;case 2->.02;case 3->.09;case 4->.16;case 5->.24;default->.20;};
   p.widgets.put(KEYS[i],w);
  }
  return p;
 }
 static Profile get(MinecraftClient mc){
  init();
  var server=store.perServer?mc.getCurrentServerEntry():null;
  boolean single=store.perServer&&server==null&&mc.isInSingleplayer();
  if(active!=null&&lastServer==server&&lastSingle==single&&lastMode==store.perServer)return active;
  lastServer=server;lastSingle=single;lastMode=store.perServer;
  String key="global";
  if(store.perServer){
   if(server!=null)key="server-"+UUID.nameUUIDFromBytes(server.address.toLowerCase(Locale.ROOT).getBytes(StandardCharsets.UTF_8));
   else if(mc.isInSingleplayer())key="singleplayer";
  }
  if(active!=null&&key.equals(context))return active;
  context=key;
  if(!store.profiles.containsKey(key)&&store.profiles.size()>=128)context="global";
  active=store.profiles.computeIfAbsent(context,k->defaults());
  if(active.widgets==null)active.widgets=defaults().widgets;
  Profile fallback=defaults();
  for(String name:KEYS){
   Widget w=active.widgets.get(name);
   if(w==null){active.widgets.put(name,fallback.widgets.get(name));continue;}
   if(!Double.isFinite(w.x))w.x=.5;if(!Double.isFinite(w.y))w.y=.5;
   w.x=Math.max(0,Math.min(1,w.x));w.y=Math.max(-1,Math.min(1,w.y));
   if(!Float.isFinite(w.scale))w.scale=1;
   w.scale=Math.max(.65f,Math.min(1.75f,w.scale));w.color|=0xff000000;
  }
  return active;
 }
 static Widget widget(Profile p,int i){return p.widgets.get(KEYS[i]);}
 static boolean perServer(){init();return store.perServer;}
 static void toggleProfiles(){init();store.perServer=!store.perServer;active=null;save();}
 static void reset(MinecraftClient mc){get(mc);store.profiles.put(context,defaults());active=null;save();}
 static boolean save(){
  init();
  Path temp=null;
  try{
   Files.createDirectories(FILE.getParent());
   temp=Files.createTempFile(FILE.getParent(),"venbu-hud-",".tmp");
   Files.writeString(temp,GSON.toJson(store),StandardCharsets.UTF_8);
   try{Files.move(temp,FILE,StandardCopyOption.REPLACE_EXISTING,StandardCopyOption.ATOMIC_MOVE);}
   catch(AtomicMoveNotSupportedException e){Files.move(temp,FILE,StandardCopyOption.REPLACE_EXISTING);}
   return true;
  }catch(Exception e){return false;}
  finally{if(temp!=null)try{Files.deleteIfExists(temp);}catch(Exception ignored){}}
 }
 static int x(Widget w,int i,int screen){return (int)Math.round(w.x*Math.max(0,screen-WIDTH[i]*w.scale));}
 static int y(Widget w,int i,int screen){return w.y<0?Math.max(0,screen-48-(int)Math.ceil(HEIGHT[i]*w.scale)):(int)Math.round(w.y*Math.max(0,screen-HEIGHT[i]*w.scale));}
}
