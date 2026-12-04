package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.item.ItemStack;
import net.minecraft.entity.EquipmentSlot;

final class VenbuHud {
 private static final long[] LEFT=new long[64],RIGHT=new long[64];
 private static int leftCursor,rightCursor;
 private static long nextStats;
 private static String fps="FPS: —",ping="Ping: —",cps="CPS: 0 / 0";
 private static final String[] PERCENT=new String[101];
 static{for(int i=0;i<PERCENT.length;i++)PERCENT[i]=i+"%";}
 private static final String[] EFFECT_ROWS=new String[5];
 private static int effectCount,lastStatsMask;
 private static java.lang.ref.WeakReference<Object> lastPlayer=new java.lang.ref.WeakReference<>(null);
 private static int lastFps=-1,lastPing=-2,lastLeft=-1,lastRight=-1;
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
  int mask=0;for(int i=0;i<HudSettings.KEYS.length;i++)if(HudSettings.widget(profile,i).enabled)mask|=1<<i;
  if(mask==0)return;
  // No clock reads, latency lookup or click counting unless the relevant
  // widget is enabled. Rebuild strings only on a changed value.
  int statsMask=mask&((1<<2)|(1<<3)|(1<<4)|(1<<6));
  if(statsMask!=0){
   long now=System.nanoTime();
   if(now>=nextStats||statsMask!=lastStatsMask||lastPlayer.get()!=mc.player){
    nextStats=now+250_000_000L;lastStatsMask=statsMask;if(lastPlayer.get()!=mc.player)lastPlayer=new java.lang.ref.WeakReference<>(mc.player);
    if((mask&(1<<2))!=0){int value=mc.getCurrentFps();if(value!=lastFps){lastFps=value;fps="FPS: "+value;}}
    if((mask&(1<<3))!=0){
     var network=mc.getNetworkHandler();
     var entry=network==null||mc.player==null?null:network.getPlayerListEntry(mc.player.getUuid());
     int value=entry==null?-1:Math.max(0,entry.getLatency());
     if(value!=lastPing){lastPing=value;ping=value<0?"Ping: —":"Ping: "+value+" ms";}
    }
    if((mask&(1<<4))!=0){int left=count(LEFT,now),right=count(RIGHT,now);if(left!=lastLeft||right!=lastRight){lastLeft=left;lastRight=right;cps="CPS: "+left+" / "+right;}}
    if((mask&(1<<6))!=0){
     effectCount=0;
     if(mc.player!=null)for(var effect:mc.player.getStatusEffects()){
      if(effectCount>=EFFECT_ROWS.length)break;
      int seconds=Math.max(0,effect.getDuration()/20);
      String duration=effect.isInfinite()?"∞":(seconds/60)+":"+((seconds%60<10?"0":"")+seconds%60);
      EFFECT_ROWS[effectCount++]=effect.getEffectType().value().getName().getString()+" "+duration;
     }
    }
   }
  }else lastStatsMask=0;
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
  c.drawTextWithShadow(mc.textRenderer,mc.textRenderer.getWidth(text)<=width?text:mc.textRenderer.trimToWidth(text,Math.max(0,width)),x,y,color);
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
     text(c,mc,PERCENT[Math.min(100,percent)],x,20,20,percent<20?0xffff6969:w.color);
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
   box(c,width,height,w.color);
   for(int row=0;row<effectCount;row++)text(c,mc,EFFECT_ROWS[row],5,3+row*12,width-9,w.color);
   if(effectCount==0)text(c,mc,"Brak efektów",5,4,width-9,w.color);
  }
 }
 private static void key(DrawContext c,MinecraftClient mc,String s,int x,int y,boolean down,int color){
  c.fill(x,y,x+20,y+19,down?color:0xb518191d);
  c.drawTextWithShadow(mc.textRenderer,s,x+7,y+5,down?0xff121315:0xffeeeeee);
 }
}
