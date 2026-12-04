package pl.venbu.core;

import com.google.gson.Gson;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.MinecraftClient;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

final class HudSettings {
 static final String[] NAMES={"Inventory HUD","Armor HUD","FPS","Ping","CPS","Keystrokes","Potion HUD","Logo Venbu"};
 static final String[] KEYS={"inventory","armor","fps","ping","cps","keys","potions","logo"};
 static final int[] WIDTH={162,49,74,74,90,66,126,60};
 static final int[] HEIGHT={54,72,17,17,17,39,66,13};
 static final class Widget {
  boolean enabled;
  double x,y;
  float scale=1;
  int color=0xffffca38;
  int backgroundColor=0xff101114;
  float opacity=.22f;
  boolean anchored=false;
  boolean details=true;
  boolean outlines=true;
 }
 static final class Profile {
  Map<String,Widget> widgets=new LinkedHashMap<>();
 }
 static final class Store {
  boolean perServer=false;
  int layoutVersion=0;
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
  // Migrate old default anchors only. Custom positions and enabled states survive.
  if(store.layoutVersion<2){
   for(Profile p:store.profiles.values()){if(p==null||p.widgets==null)continue;for(int i=0;i<KEYS.length;i++){
    Widget w=p.widgets.get(KEYS[i]);if(w==null)continue;
    double oldX=switch(i){case 0->.5;case 1,6->.98;default->.02;};
    double oldY=switch(i){case 0->-1;case 1->.65;case 2->.02;case 3->.09;case 4->.16;case 5->.24;default->.20;};
    if(Math.abs(w.x-oldX)<.00001&&Math.abs(w.y-oldY)<.00001){w.anchored=true;if(w.scale==1)w.scale=defaultWidget(i).scale;}
    if(i==0){w.opacity=0;w.outlines=false;}else w.opacity=.22f;
   }}store.layoutVersion=2;
  }
 }
 static Widget defaultWidget(int i){
  Widget w=new Widget();w.enabled=i==0||i==1||i==2||i==7;
  w.anchored=true;w.scale=switch(i){case 0->.72f;case 1->.8f;case 7->.85f;default->.8f;};
  w.opacity=(i==0||i==7)?0f:.22f;
  w.x=.5;w.y=.5;
  if(i==0)w.outlines=false;
  return w;
 }
 private static Profile defaults(){
  Profile p=new Profile();
  for(int i=0;i<KEYS.length;i++)p.widgets.put(KEYS[i],defaultWidget(i));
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
   w.scale=Math.max(.5f,Math.min(2f,w.scale));w.color|=0xff000000;w.backgroundColor|=0xff000000;
   if(!Float.isFinite(w.opacity))w.opacity=.22f;w.opacity=Math.max(0,Math.min(1,w.opacity));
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
 static void resetWidget(MinecraftClient mc,int i){get(mc).widgets.put(KEYS[i],defaultWidget(i));}
 static int scaledWidth(Widget w,int i){return (int)Math.ceil(WIDTH[i]*w.scale);}
 static int scaledHeight(Widget w,int i){return (int)Math.ceil(HEIGHT[i]*w.scale);}
 private static int clamp(int n,int max){return Math.max(0,Math.min(n,Math.max(0,max)));}
 static int x(Widget w,int i,int screen){
  int size=scaledWidth(w,i);
  if(!w.anchored)return clamp((int)Math.round(w.x*Math.max(0,screen-size)),screen-size);
  int x=switch(i){case 0->(screen-size)/2;case 1->screen/2+94;case 3->68;case 4->132;case 6->screen-size-5;default->5;};
  return clamp(x,screen-size);
 }
 static int y(Widget w,int i,int screen){
  int size=scaledHeight(w,i);
  if(!w.anchored)return clamp(w.y<0?screen-48-size:(int)Math.round(w.y*Math.max(0,screen-size)),screen-size);
  int y=switch(i){case 0->screen-45-size;case 1->screen-3-size;case 5->23;case 7->screen-size-5;default->5;};
  return clamp(y,screen-size);
 }
 static void move(Widget w,int i,int sw,int sh,double x,double y){
  w.anchored=false;w.x=Math.max(0,Math.min(1,x/Math.max(1,sw-scaledWidth(w,i))));
  w.y=Math.max(0,Math.min(1,y/Math.max(1,sh-scaledHeight(w,i))));
 }
}
