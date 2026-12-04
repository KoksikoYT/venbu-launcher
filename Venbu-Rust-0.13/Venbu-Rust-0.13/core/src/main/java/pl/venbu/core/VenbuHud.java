package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.item.ItemStack;
import net.minecraft.entity.EquipmentSlot;
import java.util.ArrayList;
import java.util.List;

final class VenbuHud {
 private static final long[] LEFT=new long[64],RIGHT=new long[64];
 private static int leftCursor,rightCursor;
 private static long nextStats;
 private static String fps="FPS: —",ping="Ping: —",cps="CPS: 0 / 0";
 private static final EquipmentSlot[] ARMOR={EquipmentSlot.HEAD,EquipmentSlot.CHEST,EquipmentSlot.LEGS,EquipmentSlot.FEET};
 static void click(int button){
  long now=System.nanoTime();
  if(button==0)LEFT[leftCursor++&63]=now;
  else if(button==1)RIGHT[rightCursor++&63]=now;
 }
 private static int count(long[] ring,long now){
  int n=0;for(long t:ring)if(t!=0&&now-t>=0&&now-t<1_000_000_000L)n++;return n;
 }
 static void render(DrawContext c,MinecraftClient mc,int sw,int sh,boolean editing){
  if(!editing&&(mc.player==null||mc.world==null||mc.currentScreen!=null||mc.options.hudHidden))return;
  var profile=HudSettings.get(mc);
  long now=System.nanoTime();
  if(now>=nextStats){
   nextStats=now+250_000_000L;
   fps="FPS: "+mc.getCurrentFps();
   var network=mc.getNetworkHandler();
   var entry=network==null||mc.player==null?null:network.getPlayerListEntry(mc.player.getUuid());
   ping=entry==null?"Ping: —":"Ping: "+Math.max(0,entry.getLatency())+" ms";
   cps="CPS: "+count(LEFT,now)+" / "+count(RIGHT,now);
  }
  for(int i=0;i<HudSettings.KEYS.length;i++){
   var w=HudSettings.widget(profile,i);
   if(!w.enabled)continue;
   int x=HudSettings.x(w,i,sw),y=HudSettings.y(w,i,sh);
   var matrices=c.getMatrices();matrices.push();
   try{
    matrices.translate(x,y,0);matrices.scale(w.scale,w.scale,1);
    draw(c,mc,w,i,editing);
   }finally{matrices.pop();}
  }
 }
 private static void box(DrawContext c,int w,int h,int color){
  c.fill(0,0,w,h,0xb518191d);c.fill(0,0,2,h,color);
 }
 private static void text(DrawContext c,MinecraftClient mc,String text,int x,int y,int width,int color){
  c.drawTextWithShadow(mc.textRenderer,mc.textRenderer.trimToWidth(text,Math.max(0,width)),x,y,color);
 }
 private static void item(DrawContext c,MinecraftClient mc,ItemStack stack,int x,int y){
  if(stack.isEmpty())return;
  c.drawItem(stack,x,y);
  c.drawStackOverlay(mc.textRenderer,stack,x,y);
 }
 private static void draw(DrawContext c,MinecraftClient mc,HudSettings.Widget w,int i,boolean editing){
  int width=HudSettings.WIDTH[i],height=HudSettings.HEIGHT[i];
  if(i==0){
   box(c,width,height,w.color);
   for(int slot=0;slot<27;slot++){
    int x=(slot%9)*18,y=(slot/9)*18;
    c.fill(x+1,y+1,x+17,y+17,0x552f3238);
    if(mc.player!=null)item(c,mc,mc.player.getInventory().getStack(slot+9),x+1,y+1);
   }
   if(editing&&mc.player==null)text(c,mc,"Inventory HUD",5,22,width-10,w.color);
  }else if(i==1){
   box(c,width,height,w.color);
   for(int j=0;j<4;j++){
    int x=j*20+2;
    if(mc.player==null)continue;
    var stack=mc.player.getEquippedStack(ARMOR[j]);item(c,mc,stack,x,1);
    if(!stack.isEmpty()&&stack.isDamageable()){
     int percent=Math.max(0,(int)(100L*(stack.getMaxDamage()-stack.getDamage())/Math.max(1,stack.getMaxDamage())));
     text(c,mc,Integer.toString(percent)+"%",x,20,20,percent<20?0xffff6969:w.color);
    }
   }
   if(editing&&mc.player==null)text(c,mc,"Armor HUD",5,10,width-10,w.color);
  }else if(i>=2&&i<=4){
   box(c,width,height,w.color);text(c,mc,i==2?fps:i==3?ping:cps,5,4,width-7,w.color);
  }else if(i==5){
   key(c,mc,"W",22,0,mc.options.forwardKey.isPressed(),w.color);
   key(c,mc,"A",0,20,mc.options.leftKey.isPressed(),w.color);
   key(c,mc,"S",22,20,mc.options.backKey.isPressed(),w.color);
   key(c,mc,"D",44,20,mc.options.rightKey.isPressed(),w.color);
  }else{
   box(c,width,height,w.color);int row=0;
   if(mc.player!=null)for(var effect:mc.player.getStatusEffects()){
    if(row>=5)break;
    int seconds=Math.max(0,effect.getDuration()/20);
    String duration=effect.isInfinite()?"∞":(seconds/60)+":"+((seconds%60<10?"0":"")+seconds%60);
    text(c,mc,effect.getEffectType().value().getName().getString()+" "+duration,5,3+row*12,width-9,w.color);row++;
   }
   if(row==0)text(c,mc,"Brak efektów",5,4,width-9,w.color);
  }
 }
 private static void key(DrawContext c,MinecraftClient mc,String s,int x,int y,boolean down,int color){
  c.fill(x,y,x+20,y+19,down?color:0xb518191d);
  c.drawTextWithShadow(mc.textRenderer,s,x+7,y+5,down?0xff121315:0xffeeeeee);
 }
}
